---
parent: rules
prefix: NC-GYM-CARD-RULES-SWITCH
---

# rules — A Year That Changes Its Rules Version

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `mid-year-rule-design.md` (rules version 5 and the change from version 4 to 5 under one manifest), `stand-in-design.md` (rules version 6)
Specs: `mid-year-rule-specs.md` (`NC-GYM-CARD-RULES-SWITCH-054` and higher)
Examples: `year-change-examples.md`
Decision: `../decisions/year-change.md`
Models, streams and test vectors: `gym/card-year/third-model/year-change/`

## 1. Context

An issuer changes its rules on a day in the middle of the year, and the accounts stay. Until that day nobody has to know that the change will come. This document says what such a year is.

The year has **two parts**, and each has a manifest of its own. The first part is an ordinary run of the older version, stopped at a savepoint. The second part goes on from that savepoint under the next version. Its manifest, the *successor manifest*, names the first one, the savepoint and what the first part had written.

It is no rules version. It adds no record kind, no slot, no byte and no code. It adds three run parameters that say what stood before, one rule for the change from version 5 to 6, and the statement of which versions a year may change between.

**Two forms.** `mid-year-rule-design.md` §9 defines a change from version 4 to 5 in a run with *one* manifest, which names version 5 from January. That form stays as it is, with its own claim. The first line of a manifest tells the two apart: `format = 1` is an ordinary manifest, and everything that ever held for a run with one holds unchanged; `format = 2` is a successor manifest. A run with an ordinary manifest has none of the three parameters, and its manifest, tag, images and outputs are the bytes they are without this document.

This document is written at the level of the rules. The files of the two directories and the checks at a start are in `../engine/engine-design.md` §5.8, the lines of the manifest in `../world/world-design.md` §6.4, the comparison in `../proof/proof-design.md` §9.9.

The area rests on no published payment rule. When and how an issuer changes its own systems is the issuer's affair, and what is defined here serves a claim about the engine.

## 2. Terms

| Term | Meaning |
|---|---|
| Changed year | A year in two parts with two manifests |
| Changed run | The older form: one run with one manifest, whose first lives apply version 4 (`mid-year-rule-design.md` §2) |
| Pair | The two versions, "5 to 6" for example |
| `E` | The barrier at which the version changes, and the `sequence_id` of its CHECKPOINT |
| First part, second part | The records up to and including the CHECKPOINT of `E`, and those after it |
| First manifest | The ordinary manifest of the first part |
| Successor manifest | The manifest of the second part |
| Closed barrier | One at which `window_base = window_next` on every account: no request waits for settlement |
| Unlevelled stretch | In a change from 5 to 6: from the CHECKPOINT of `E` to the first TICK accepted after it, that TICK not included |
| Levelling | What that TICK does to `network_next` (§5) |
| Whole year | A run that applies the newer version from the first record |
| Witness | A byte of the table at `E`, or of the outputs up to it, that the older version and the newer one write differently |

*Barrier*, *clean* and *TICK* are those of `rules-design.md`. An accepted TICK is *effective* or *ignored* (§6.1 there).

## 3. Which Versions a Year May Change Between

**The rule.** A year can go on under other rules only where a table of the older version is already a table of the newer one. Five conditions say when:

1. The newer version has the same kinds and the same number of slots, and addresses them in the same way. A slot has no place in a table that was made without it.
2. The parameters that both versions have keep their values.
3. Each field that the newer version adds says something true when it is 0, for every account, approval and statement that can stand there at `E`. Where it does not, a rule of the change fills it from what the slot holds.
4. The fields that both have keep their place, and every value that can stand in one at `E` means in the newer version what it means in the older. Where that holds at some barriers alone, only these can be offered.
5. The newer rules give an outcome to everything the older ones can leave behind.

So **a version that adds a kind of slot, or gives another meaning to a value that stands at `E`, cannot be changed into.** That a pair meets the conditions makes a change *possible*. It is *offered* only with streams, a comparison and planted faults of its own. Nothing is converted at `E`: a rule of the change is a rule for a record, and it reads and writes what any rule may.

| Pair | Offered | Reason |
|---|---|---|
| 1 to 2 | no | Condition 3. A statement of version 1 has `minimum_due` 0, and that is false of a statement with a balance |
| 2 to 3 | no | Condition 3. Version 3 takes five of the 48 bits in which version 2 counts payments as marks of owed numbers. At `E` they are 0, which says that no number is owed, and version 2 may have passed one over |
| 3 to 4 | no | The conditions hold: the second from which a term runs has been kept since version 1. No test looks at the pair (below) |
| 4 to 5 | **yes** | All five hold, with no rule of its own. A limit of 0 is no limit |
| 5 to 6 | **yes** | Condition 3 fails for one field, and §5 fills it |
| 4 to 6, and any other pair that leaves out a version | no | It would be two changes at one savepoint. No test looks at it, and it shows nothing that the two do not show |
| to a version above 6 | no | Until the text of that version offers it. What the conditions say of each planned area is in `../decisions/year-change.md`, *Later areas* |
| from a version to a lower one, or to itself | no | A higher version leaves state that the lower one does not know. Version 4 would leave the limits in the table and enforce none |

A pair is *offered* when a program accepts it. Two are. "Leaves out a version" is meant along the versions that build on each other: the version before a newer one is the one that its text stands on, whatever the numbers between them.

A year changes once. A second part is not the first part of another, and neither is a run of which a part was applied with another version than its manifest names (`SWITCH-093`, §6).

**Going back** is refused at three places. The command that writes a successor manifest does not write one for a lower version. A start refuses a successor manifest whose versions are not one of the two pairs. And the savepoints of the second part carry its tag, so a start under the first manifest finds them foreign: a table with the state of the newer version cannot get into the hands of the older one (`../engine/engine-design.md` §5.8).

## 4. The Outcome

A changed year has the run parameters of its newer version `R`, and three more:

| Parameter | Meaning | Accepted |
|---|---|---|
| `PRIOR_R` | rules version of the first part | 4 where `R` is 5, 5 where `R` is 6 |
| `CHANGE_EPOCH` | `E` | `1 ..= 2^64 − 1`, the `sequence_id` of a CHECKPOINT that the run accepts |
| `PRIOR_TAG` | the `RUN_TAG` of the first part | `1 ..= 2^64 − 1`, other than `RUN_TAG` |

The first two stand in the successor manifest. `PRIOR_TAG` follows from the first manifest, as `RUN_TAG` does from the second. All other parameters have one value for the whole year; those that only `R` has mean nothing in the first part.

1. **The first part** is applied with version `PRIOR_R` and `PRIOR_TAG`, up to and including the CHECKPOINT of `E`. What is committed there, and both outputs, are those of an ordinary run of that version, byte for byte. A record that only `R` knows is a dead letter in this part, and stays one.
2. **The second part** is applied with version `R` and `RUN_TAG`, to the table committed at `E`. It goes on with the outputs and with the last accepted epoch. The table is not touched before the first record.
3. **Between 5 and 6** the network's number is levelled (§5). Between 4 and 5 nothing is.

Whether and where either part was stopped, killed and resumed is no part of the outcome.

**What the tag does.** `WORLD.run_tag` is `PRIOR_TAG` from the first accepted TICK of the year on and `RUN_TAG` from the first one after `E`. So each savepoint says to which part it belongs. The two tags have to differ, and §5 needs that too.

## 5. From 5 to 6: The Network Begins in Mid-Year

`AUTH.network_next` is one more than the highest request number the network has seen. Every request writes it in version 6, and version 5 leaves it 0. At `E` it is therefore 0 on an account with a hundred requests, and that is false: condition 3 of §3.

**What it costs to leave it so.** The network recognises a repeat by its number. A request of the first part that is offered again, late, passes for a new one.

### 5.1 The levelling

**The first TICK accepted after `E` sets `network_next` to `window_next` on every account,** whether the TICK is effective or ignored, and whether the account is open or not. No other TICK changes the field.

- **The value.** `window_next` is one more than the highest number the account has recorded, and the network has seen the same requests. In the whole year the two are equal at every barrier (VS1). `network_next` is never the greater one before the levelling: at `E` it is 0, and a request that raises it to `n + 1` finds or makes `window_next` at least that. So "to `window_next`" and "to at least `window_next`" are one rule.
- **The TICK recognises itself** by the tag. Every accepted TICK writes `RUN_TAG` into WORLD, in both of its branches. The one that finds another tag there is the first after `E`. The mark and the number are written in one step and committed in one table, so no restart can separate them, and nothing about the change has to be remembered beside the table.
- **It happens in every changed year that goes on.** A stream that a program accepts has an accepted TICK between the CHECKPOINT of `E` and the next one (§6).

**Why not only in a settlement step.** An ignored TICK is accepted and writes the tag. A rule that left the levelling to the first effective TICK would then not find its mark any more, and the account would stay unlevelled to the end of the year (example J09).

**Why not at every TICK.** The outcome of a right program would be the same, since the two numbers are equal at every later TICK anyway. But take a program that loses `network_next` at a restart. In a well-formed year every barrier stands directly behind a TICK, so such a rule would repair the number before anybody looks, at every barrier of every such year, and no request of one would show the loss. With the levelling at the first TICK alone, the next barrier after the restart has a wrong number on every account that made no request since (example J24). The rule must not hide the fault that the comparison is there to find. A program that levels at every TICK and loses nothing is right by its bytes; §10 says so.

### 5.2 Before the levelling

In the unlevelled stretch the network goes on without the numbers of the first part. Two things that a year without a change excludes can happen:

- **A late request with a number that the account has recorded.** The account drops it, as always. The network has not seen the number, so it answers, and where it approves, its two counters rise. Nothing reaches the merchant, nothing is held.
- **A late request with a new number below `window_next`.** It can only stand there when `E` is inside a window. The whole year declines it as overtaken. Here the network approves it when the limits allow, and it reaches the merchant (example J06).

`network_next` rises in the stretch with every accepted `AUTH_DECIDE`, whatever becomes of it in the account.

| Case | In the changed year | In the whole year | Example |
|---|---|---|---|
| The next request, in time or late | right at once | the same | J01 |
| Late repeat of 20,000 directly after the change, then requests 2 and 3 of 20,000, late | the repeat is dropped and uses up 20,000; 2 approved, **3 declined** | the repeat uses nothing; 2 and 3 approved | J02 |
| The same after the first TICK | 2 and 3 approved | the same | J03 |
| The account makes no request after `E` | the numbers are equal from the first TICK on | equal | J04 |
| `E` between two requests of one window, then a number never seen between them, late | **approved** and sent on | declined | J06 |
| The window is overtaken before and after `E` | what was overtaken in the second part is declined | declined | J07 |
| The first TICK is ignored | levelled all the same | — | J08, J09 |
| No TICK at the hour, or for hours | the stretch is longer | — | J10 |
| A request limit of 3, two used before `E`; one late, one in time | the late one is counted; the next is refused by the limit | the same | J15 |
| A restart exactly at `E`, and one before the first TICK | the same outcome | — | J23 |

**What late repeats can use up** is bounded by the limits themselves: at most `STANDIN_DAY_SUM` cents and `STANDIN_DAY_COUNT` approvals, 50,000 cents and five with the default values, until the counters next start again (example J12). A purchase can then be declined that a whole year would approve.

**What follows can also be approved where the whole year declines it,** in two ways (example J31). A purchase that the network declined holds nothing, so the money is there for a later one. And of several late purchases a smaller one can fit under the sum where in the whole year a greater one before it took the room. What a change at a closed barrier keeps is every limit: the account's credit limit and request limit, and the three limits of the network (one amount, the sum and the number of a day), whose counters are never below what it approved since they last started. An overtaken request reaches the merchant only after a change inside a window (J06). After one at a closed barrier the account drops it, whatever the network says.

No well-formed stream holds such a repeat.

## 6. Where a Change Is Offered

The rules define an outcome for every accepted CHECKPOINT and every stream. A program offers less:

- **Between 5 and 6 only a closed barrier.** Then no log entry is open at `E`, every number below `window_next` is decided, and the second kind of request in §5.2 cannot occur. A clean barrier is always closed. One that is not clean can be: a payment may wait there.
- **Between 4 and 5 every CHECKPOINT after the first accepted TICK,** also one inside a window (example J26). A savepoint from before the first TICK carries no tag, for either pair, and no start takes it (`../engine/engine-design.md` §5.4).
- **An accepted TICK between the CHECKPOINT of `E` and the next accepted one,** for both pairs. It gives every later savepoint the tag of the second part, and the savepoint of `E` stays the only one with the first tag from which the second part may begin. A stream in which `E` is the last barrier has no such TICK before a next one, and is refused as well.
- **A first run with one version.** A run whose January was applied with version 4 under a manifest of version 5 has changed already, and a year changes once (`SWITCH-093`). Its bytes are those of a year of version 5, but what its manifest says of its first part is not so.

Every barrier of a well-formed stream directly follows an effective TICK, so a well-formed year loses none by this, but for its last.

## 7. The Successor Manifest

**When it is written, and by whom.** The first part runs under its own manifest until somebody stops it. Then a command makes the second directory. It reads the newest savepoint of the first run and so learns `E`; it checks §3 and §6; it makes or takes the stream of the second part; it copies the first manifest, that one savepoint and the two outputs up to `E`; and it writes the successor manifest last. It only reads the first directory. Killed before the last step, it leaves a directory without a manifest, which is no run, and it can be given again.

**The stream of the second part begins with the records of the first part**, byte for byte, up to and including the CHECKPOINT of `E`. The pipeline finds its place in a stream by the CHECKPOINT it resumes from, so that one has to be in the file. Nothing is asked of the records that the first stream had after `E`: a first run may have been given the whole year.

**What the manifest holds**, beside the lines that every manifest of version `R` has:

| It names | So that |
|---|---|
| the version of the first part, and the identity of the first manifest | the copy beside it can be recognised |
| `E`, the number of records up to its CHECKPOINT, and their SHA-256 | the beginning of the stream is that of the first part |
| the state root of the savepoint of `E` | exactly one foreign savepoint is admitted |
| the lengths and SHA-256 of egress and dead letters at `E` | what the first part wrote is what is continued |
| every parameter that both versions have, once more | the second part takes its constants from one text, and "the same parameters" is a comparison of lines |

Its own identity covers all of it, and `RUN_TAG` follows from that identity.

**What a directory with one is refused for:** a first manifest that is missing or another; a common parameter that differs; another epoch, root, beginning or output; a pair that is not offered; a stream without the TICK; every savepoint of the first part but that of `E`; and no savepoint at all. An ordinary directory without a savepoint starts from the first record. Here that would apply the newer version to the whole year and cut the outputs to nothing. The list with its codes is in `../engine/engine-design.md` §5.8, and example J29 goes through it.

**A savepoint of the first part after `E`** is the forgery that asks for the exact root. Let the first run go on past `E` under its own manifest, over a stream whose next CHECKPOINT comes without a TICK between. That savepoint has the first tag, the right number of slots, and a CHECKPOINT of its epoch at its place. The records after `E` in it were applied with the older version, and nothing in it says so. It is refused for its epoch and its root, and before that the stream is refused for the missing TICK.

## 8. How a Changed Year Is Judged

| What | Compared with | Masked |
|---|---|---|
| Every table up to and including `E`, and both outputs up to there | an ordinary run of `PRIOR_R` under the first manifest | nothing |
| Every table, and both outputs | the oracle, given both versions, `E` and both tags | nothing |
| Pair 4 to 5: every table, and both outputs | the whole year, when no `LIMIT_SET` stands before `E` that version 5 accepts | `WORLD.run_tag` |
| Pair 5 to 6: the same | the whole year, when two things hold: no record before `E` is accepted by one version and rejected by the other, or answered differently; and no late, routed request with a number below `window_next` stands in the stretch | `WORLD.run_tag`; and `network_next` up to the first TICK after `E` |

The second row is the one that decides. The two versions of the third and fourth differ where the conditions do not hold, and rightly so.

### 8.1 Did the older version run?

A program could apply the newer version from January and say that it did not. The bytes show it only where the two versions write different ones: at a **witness**.

| Pair | A witness stands in |
|---|---|
| 5 to 6 | **every year with an accepted `AUTH_DECIDE` before `E`.** Version 6 writes `network_next` with each, and version 5 leaves it 0. J01 has one: 0 at `E`, where version 6 has 1 |
| 4 to 5 | **no generated year.** It takes a `LIMIT_SET` in the first part that version 4 rejects and version 5 would accept, and a well-formed stream has no record that is rejected. J25 has one, in a stream made by hand |

A comparison therefore needs, for each pair, at least one stream with a witness, and shows there that a program which applies the newer version throughout is found. Its report names for every stream whether it has one.

### 8.2 The two forgeries

`mid-year-rule-design.md` §10.5 states two that pass the comparison of a changed run. In a changed year:

| Forgery | 5 to 6 | 4 to 5 |
|---|---|---|
| **A program that lies:** it applies the newer rules throughout | **closed** in every year with an accepted `AUTH_DECIDE` before `E` | **closed** in a stream with a witness, **open** in every generated year |
| The same program, which also puts back the bytes at which the two differ | open: its bytes are those of the older rules, and bytes show no more | open |
| **Evidence written by hand** | **narrowed.** The outputs, the table at `E` and the two manifests can be computed again by anyone, so wrong results show. That processes were started, killed and resumed is attested until somebody repeats it | the same |
| That the first manifest was written before anybody thought of the change | open: attested | open |

## 9. Invariants

The table at `E` belongs to the first part and is judged with the invariants of `PRIOR_R`; every later one with those of `R`. After a change from 4 to 5 all of them hold as they stand. After one from 5 to 6 two have a bound:

| Id | In a changed year |
|---|---|
| VS1, `network_next = window_next` | from the first accepted TICK after `E` on. At a barrier in the unlevelled stretch, `network_next <= window_next`. No stream that a program accepts has a barrier there, so in every accepted year VS1 holds at every barrier after `E` as it stands. The barrier of `E` itself is one of the first part, whose `R` is 5 (`SWITCH-058`, `SWITCH-074`), so VS1 is not asked there and V13 wants 0 |
| VS6, the counters equal the network's approvals since the last reset | they may be higher when a late request that the account dropped stands in the stretch, until the counters next start again |

VS2 to VS5 hold unchanged. The network's counters rise only within its limits, in the stretch as elsewhere, so VS2 is kept. No approval of the first part has code 6 or 7, and no request of it was late, which agrees with VS5.

VL5 compares the request limit with the `LIMIT_SET` records of the stream. After a change from 4 to 5 those of the first part are dead letters and do not count.

## 10. What No Check Can See

**A generated year that changes from 4 to 5 can never show by its bytes that version 4 ran.** Up to the first limit the two versions write the same bytes, and the first limit stands after `E`, or the generator would have made a dead letter. All that speaks for it is the record that each life leaves of itself.

**A program that knows what to hide.** Whoever applies the newer rules and puts the older bytes back passes, for both pairs. What cannot be told apart by its bytes is not told apart here.

**Which rule of levelling a program has.** One that levels at every TICK, and one that levels again at the first TICK after each restart, give the right bytes as long as they lose nothing. The comparison finds them only with a planted loss, and only the source tells them apart.

**Nine misreadings that pass every invariant.** The invariants of §9 hold on every table that these leave, and the comparison with the oracle finds each. Each breaks the example beside it:

- *the network takes window_next for the number it has seen* (J06);
- *a request that the account drops moves nothing of the network* (J02);
- *a dropped request is counted and its number is not noted* (J13);
- *in the stretch only a late request raises the number* (J13);
- *the second part keeps the tag of the first* (J01);
- *the epochs begin again* (J20);
- *the holds of the window are lost at E* (J06);
- *a process that begins at E does not know that no TICK has come* (J23);
- *a TICK that is rejected levels* (J32).

Two of the nine do not get that far in a program. A second part with the tag of the first writes savepoints that the next start and `check` refuse as foreign (`NC-GYM-CARD-ENGINE-RUN-247`, `NC-GYM-CARD-PROOF-537`). One whose epochs begin again commits a CHECKPOINT that is not behind `E`, and `run` fails on it (`NC-GYM-CARD-PROOF-066`). For the other seven the oracle is all there is.

A tenth is all but silent: *the first CHECKPOINT levels, not the first TICK*. At every barrier the numbers are then right, and VS6 finds the late repeat that was let through between the two only where one stands there.

**The order of the two manifests.** A successor manifest names a first one, so it was computed after it. When the first was written, and what its author knew, is in no file.

**No well-formed year holds the case that the levelling is for.** In one the numbers of an account rise and no request comes twice. An account that is never levelled then answers every request rightly, and the fault shows as a wrong number in the table and nowhere else. The late repeat stands in streams made by hand (J02, J12).

**The image of `E`, altered by hand,** with a successor manifest written for its new root, starts. The hash guards against accident. The oracle's table at `E` differs.

## 11. House Rules

| Id | Rule | Value |
|---|---|---|
| HR-X1 | Which versions a year may change between | 4 to 5 and 5 to 6, once in a year, never back |
| HR-X2 | When the newer version begins | with the record after the CHECKPOINT of `E`; what the older one rejected stays rejected |
| HR-X3 | What the network knows after a change from 5 to 6 | nothing of the first part until the first accepted TICK; from then on the numbers the account has recorded |
| HR-X4 | Where a change is offered | from 4 to 5 at every CHECKPOINT after the first accepted TICK; from 5 to 6 at those where no request waits for settlement; for both, only with a TICK before the next CHECKPOINT |
| HR-X5 | The limits of the network on the day of the change | begin whole at `E`: what the issuer approved earlier that day does not count against them |

## 12. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/year-change.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **A rules version for the change** | None; run parameters | A version of its own | The two parts have versions already. What is new is that a year has two. |
| **Where the levelling stands** | At the first accepted TICK | At the first effective one; at a start; in the operator, from the account's bytes | An ignored TICK takes the mark away. A start applies no record, and the rules know of none. The network's operator may read only its own bytes, and `window_next` is the issuer's. |
| **The mark** | The tag in WORLD | A new byte; the epoch in the program's memory | The tag is there and is written by the same TICK. A program's memory is lost at a restart. |
| **What the levelling writes** | `window_next` | The greater of the two numbers | They are the same rule (§5.1), and one of them can be tested. |
| **A change from 5 to 6 inside a window** | Defined, not offered | Offered; undefined | An overtaken request reaches the merchant (J06). Undefined, the oracle could not judge a program that does it. |
| **The counters at the levelling** | Left alone | Set to 0 | An approval that the network gave between `E` and the TICK is real, and its limits go on. |
| **`E` and the older version** | Lines of the second manifest | Lines of the first | The first part is a year in its own right, and its manifest says nothing of a change. |
| **The older form** | Stays | Replaced by this one | Its bytes, digests and claim are recorded. It shows that one stream under one tag does not depend on where the program changed. |

## 13. Requirement Lines

The numbers stand for `NC-GYM-CARD-RULES-SWITCH-…`.

| Section | Lines |
|---|---|
| §1, two forms | 054 |
| §3, pairs | 057, 080, 081 |
| §4, parameters | 054, 055, 056 |
| §4, the outcome | 058 the first part, 059 the second, 060 outputs and epoch, 061 what was rejected, 070 stop and resume, 071 no conversion |
| §5, the levelling | 062 and 063 the stretch, 064 the first TICK, 065 no other, 066 not between 4 and 5 |
| §6, where it is offered | 076, 077, 078, 093 |
| §7, the manifest | 079, 080, 082 |
| §8, the comparison | 067, 068, 069, 083 to 087, 089 to 092 |
| §8.1, the witness | 086, 087, 089 |
| §9, invariants | 072 VS1, 073 VS6, 074 by which version, 075 the others |
| §10, the report | 088 |

## 14. Open Questions

1. Whether a year may change twice. A successor manifest could name another, and each start would check the chain.
2. Whether a change may give a parameter that both versions have another value. Each parameter would need a rule for what is open at `E`: a hold whose term becomes shorter, a statement that is not yet due.
