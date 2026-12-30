---
node: card-year
---

# Decision: A Change of Rules Version in a Running Year

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

A year can change its rules in the middle: one process stops at a savepoint, and the next one goes on from it under a newer rules version, without converting the savepoint. Rules version 5 defines this for one pair, from version 4 to version 5 (`../rules/mid-year-rule-design.md` §9). It leaves three things open:

- **The old rules are only said to have run.** One manifest names version 5 from January. That version 4 was applied up to the change is a statement of the program about itself, and no byte shows it.
- **No other pair is defined.** Version 6, in which the network answers for a late issuer, refuses the change from version 5. The network keeps a request number of its own, and nothing says how that number begins in the middle of a year.
- **The change ends before the first request limit.** A year whose stream has already had a record that only the new version knows cannot change any more.

This page settles which changes a year may make, how the network begins, and what a changed year shows by its bytes. It adds no rule about money, no record kind, no slot byte and no rules version. The completed stand-in is a separate matter (`stand-in-complete.md`); neither page needs the other.

Words are used as the leaves define them: *window*, *settlement step*, *effective* and *accepted* TICK in `../rules/rules-design.md` §1.1 and §6.1; *barrier* and *clean barrier* in its §7; *changed run*, *throughout run* in `../rules/mid-year-rule-design.md`. An accepted TICK that is not effective is *ignored*: it closes no window, but it does write the run's tag. Six more words:

| Word | Meaning |
|---|---|
| Pair | The older and the newer version of a change, as in "5 to 6" |
| `E` | The barrier at which the year changes its version |
| First part, second part | The records up to and with the CHECKPOINT of `E`, and those after it |
| Successor manifest | The description of the second part. It names the first |
| Witness | A fact in the bytes at `E` that shows which version wrote them |
| Levelling | Setting the network's request number to the account's, once, after a change from 5 to 6 |

**Sources.** This is a matter of the project alone; no payment rule speaks to it. The statements about the engine come from its design (`../engine/engine-design.md` §5) and from its code, read and not run. **No change to the engine is needed**: the check of a savepoint's tag, the manifest and the settlement step all belong to the card year.

## 2. Criteria

The first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, existing runs keep every byte.** A year without a change, and one that changes in version 5's own way, have the manifest, images and outputs that they have without this page.
- **K1, attested is not observed.** A claim that rests on what a program or a person says is called attested.
- **K2, one outcome for every stream,** computed from run parameters and records alone.
- **K3, an attack that can fail** lands with it.
- **K4, no error in the cardholder's disfavour that lasts,** and none that approves what a whole year under the new version would refuse.

## 3. The Choices

### Choice A. Which changes may a year make?

**A1. Only from 4 to 5,** before the first record that the two versions treat differently.

**A2. Any pair whose text defines it.** The outcome is: the old rules up to `E`, then the new rules on the table committed at `E`. A pair is defined when all of these hold:

1. The table has the same number and kinds of slots under both.
2. The parameters that both versions have are equal.
3. Each field that the new version adds means something true when it is 0, or a stated rule fills it.
4. A field that both versions have keeps its layout and its meaning, for every value the old version can leave.
5. The new rules define an outcome for every state that the old ones can leave.

**A3. By conversion.** A program rewrites the image at `E`. That can bridge any pair. It gives up what the change of version exists to show, that a savepoint survives a new program without conversion.

**Recommended: A2,** from an older version to a newer one, once in a year, for two pairs: 4 to 5 and 5 to 6.

| Pair | By the five conditions |
|---|---|
| 4 to 5 | Defined, no rule needed. 0 means that no request limit was set. A limit that version 4 rejected before `E` does not exist afterwards |
| 5 to 6 | Defined with one rule, choice B. Request limits that are set, holds and payments go on as they are (case N7) |
| 5 or 6 to 7 | **Not defined.** Version 7 notes which parts of a purchase it has charged. One that was charged before `E` has no part noted, so a repeat of its clearing would be charged a second time |
| 7 to 8, 15 to 16 | Might be, each with a text of its own. In the second, byte `38` of AUTH changes its layout (condition 4), and a limit above 31 approvals could not go on |
| 1 to 2, 2 to 3, 3 to 4 | Not judged |
| Any pair that adds a kind of slot, as refunds and all later areas with slots of their own do | **Never,** by condition 1: the slot numbers follow from the run parameters |

So the machinery serves two pairs and perhaps two more. It is worth building once and not worth making more general.

### Choice B. How does the network begin in the middle of a year?

In version 6 the network keeps `network_next`, one more than the highest request number it has seen for the account. The account keeps the same in `window_next`. In a whole year of version 6 the two are always equal. In a table that version 5 wrote, the first is 0. The network's operator cannot read the second, because it reads only its own bytes. So a late request with an old number looks new to it.

**B1. Refuse the pair,** as version 6 does.
**B2. Begin at 0** and leave it. Each account's number is right again after its next request.
**B3. Level at the next settlement step.**
**B4. Level at the first accepted TICK of the second part, effective or not,** and offer the change only at a barrier where no window is open.
**B5. Convert the image at `E`.** This is A3 for one field.

*Where no window is open* means: in the table at `E`, `window_base = window_next` for every account. The command that makes the second part reads this from the table. Every request number offered before `E` is then below `window_base`, and the account drops such a request whatever the network answers.

The limits are $500 a day, $200 for one approval. Requests up to number 39 came before `E`, except where the case says otherwise. "Late" means that the network answers.

| Case | B2 | B3 | B4 | B5, and a whole year of version 6 |
|---|---|---|---|---|
| N1. The next request is 40, in time | right at once | right at once | right at once | right |
| N2. In the first window: 37 again, $200, late; then 40 and 41, $200 each, late | 37 is dropped but uses up $200; 40 approved, **41 refused** | as B2 | as B2 | 37 refused, not counted; 40 and 41 approved |
| N3. The same, after a settlement step | **41 refused** | 40 and 41 approved | 40 and 41 approved | 40 and 41 approved |
| N4. The account makes no request after `E` | the two numbers differ to the end | equal after the step | equal after the TICK | equal |
| N5. `E` inside a window, after requests 38 and 40. Then 39, never seen before, $200, late | **39 approved**, and sent to the merchant | **39 approved** | the change is refused at this `E` | 39 refused, as overtaken by 40 |
| N6. An ignored TICK comes first, then a settlement step, then the requests of N2 | 41 refused | **41 refused**: the ignored TICK has replaced the mark by which the step would know that it is the first | 40 and 41 approved | 40 and 41 approved |
| N7. A request limit of 3 per cycle, two used before `E`. Then one late request of $50, and one in time | the late one is counted and approved by the network; the next is refused by the limit | the same | the same | the same |

**Recommended: B4.**

- **What marks the first TICK.** Slot 0 still holds the tag of the first part, and every accepted TICK writes the tag of the second. So the TICK that finds the other tag is the first one, and it levels in both of its branches: `network_next` becomes the greater of itself and `window_next`. The rule reads the TICK, the table and the run's constants, as a settlement handler must. Mark and number are committed together, so a kill cannot separate them.
- **Why not at every TICK.** That would repair a program that loses the number at a restart, and so hide the fault.
- **What remains is N2.** It needs an old request, repeated and late, between `E` and the first TICK. No well-formed stream has one. Nothing is approved that a whole year would refuse. A purchase can be refused that a whole year would approve, until the network's counters start again.
- **What is given up:** a change inside a window, for this pair. Every CHECKPOINT of a well-formed stream directly follows an effective TICK, so no generated year loses a barrier by it. The pair 4 to 5 keeps its changes inside a window.

### Choice C. How is a changed year described?

**C1. One manifest,** as in version 5, and an option of the command that runs the first part.
**C2. One manifest with lines** that name `E` and both versions.
**C3. A successor manifest.** The first part is a run of the old version, with an ordinary manifest that names no other. A second manifest names the first.

| | C1 | C2 | C3 |
|---|---|---|---|
| Is the change part of the input? | no | yes | yes |
| Can the first part hold a record that only the new version knows? | no, the change is refused | yes | yes |
| Does a savepoint show to which part it belongs? | no, one tag | no, one tag | yes, two tags |
| Did the first part not know of the change? | it did | it did | so its manifest says; that it was written first is attested |
| Guard against foreign savepoints | unchanged | unchanged | one exception, choice D |

Levelling needs a run that knows `E`. C2 would do for that, with a time in place of the tag. C3 is preferred for the third and fourth row.

**Recommended: C3.** Its content:

| In the successor manifest | Checked by the start against |
|---|---|
| Identity of the first manifest | the SHA-256 of the first manifest's text, of which a copy lies in the new directory |
| Rules version of the first part | the copy's own line |
| All parameters that both versions have: accounts, dates, approvals per account, issuers, fees, term of a hold | the copy, line by line: they must be equal |
| The parameters that the new version adds | their accepted values |
| Epoch `E`, and the state root of its image | the image |
| Number of records of the first part, and their SHA-256 | the beginning of the new stream. The engine looks for the CHECKPOINT of `E` in the file it reads on, so that file begins with the first part's records |
| Lengths and SHA-256 of egress and dead letters at `E` | the copied outputs |
| Its own version, kind of stream, length and hash of the whole stream, slot count, identity | as in every manifest |

It has a `format` number of its own, so that a program that knows only ordinary manifests refuses it. An ordinary manifest keeps its text and with it its identity: no digest recorded for versions 1 to 5 moves.

**It repeats the common parameters** although the copy has them. A start then derives its constants from one text, as it does for every run, and condition 2 of choice A becomes a comparison.

**Who writes it.** A command, given the directory of the stopped first run and the new stream. It reads the newest savepoint, makes the checks of the table and those of choices B and D, copies the first manifest, that one image and the two outputs up to `E`, and writes the new manifest last. Killed before that, it leaves a directory without a manifest, which is no run. It only reads the first directory. `E` is always the newest savepoint of the first run.

**The place in the scheme.** Two run parameters come with it: the version of the first part, and `E`. An ordinary run has neither. The oracle receives both. Levelling belongs to the pair 5 to 6 and not to "version 6 or higher". So two runs of version 6 over one stream may differ, and it is a run parameter that makes them differ. A run with a successor manifest accepts no version but its own, and refuses every option that names one.

### Choice D. Which savepoints does a start accept?

A start refuses every savepoint whose tag is not the run's own. The second part has to begin from one that carries the tag of the first.

**D1. Any image with the tag of the first part, from `E` on.** An image after `E` can carry the old tag, when no TICK stood between.
**D2. Exactly one image: that of epoch `E`, with the state root that the manifest names.** So that no other is ever needed, the second stream must have an accepted TICK between the CHECKPOINT of `E` and the next one. The command and every start check this, and refuse a stream without it.

**The forgery that D1 lets through.** Someone lets the first run go on under its own manifest past `E`, over a stream whose next CHECKPOINT comes without a TICK between. That image is copied into the directory of the second part. Its tag, its slot count and its barrier record all fit. The records after `E` were applied under the old version, and nothing shows it. Under D2 the image is refused for its epoch, and the stream itself is refused before that.

**Recommended: D2.** Every well-formed stream has a TICK at each midnight and none loses anything. The rest follows:

- An older image of the first run is not copied, and is refused as foreign if somebody puts it there.
- If the image of `E` is damaged before the second part has committed, no valid image is left and the start refuses. The way out is to run the command again: the first directory is untouched.
- An image of the second part carries the second part's tag, always. Each part therefore has a tag of its own.

**An old version cannot take over a new table.** Suppose a version 5 table with request limits is given to a process that applies version 4. Version 4 would leave the limits in place and enforce none. Under C1 only the refusals of the command prevent this, since both parts have one tag. Under C3 and D2 the table carries the second part's tag, and a start under the first manifest refuses it as foreign. That closes the case for years changed in this way. It stays open, and is said to be, for a year changed in version 5's own way, for the option that switches off version 5's refusals, and for a test that builds a pipeline without a start.

### Choice E. What may be claimed about the old rules?

Two forgeries pass the comparison of version 5: *a program that lies*, which applies the new version throughout and reports that it applied the old one first; and *evidence written by hand*, for runs that never took place.

**The witness.** The bytes at `E` show which version wrote them only if the two versions write different bytes on the records before `E`.

| Pair | Is there a witness? |
|---|---|
| 5 to 6 | **In every year with at least one accepted request before `E`.** Version 6 writes `network_next` at each request, and version 5 leaves it 0. No special record is needed |
| 4 to 5 | **In no generated year.** It would be a request limit in the first part, which version 4 rejects. The generator stops when a record of a well-formed stream is rejected. Only an edited or handmade stream can hold it |

**What the pages then claim**

| Forgery | 5 to 6 | 4 to 5 |
|---|---|---|
| A program that applies the new rules throughout | **closed**: its table at `E` differs from the oracle's under version 5, in every year with a request before `E` | **closed only in a stream with a witness; open in every generated year,** and stated there |
| A program that applies the new rules and hides just the difference | open: its bytes are those of the old rules, and bytes show no more | open, the same |
| Evidence written by hand | **narrowed**: anyone can compute the outputs again, so wrong results show. That processes were started, killed and resumed stays attested until someone repeats it | the same |
| That the first manifest was written before the change was thought of | open, attested | open, attested |

**E1. Demand a witness of every stream.** Every generated year of 4 to 5 would fail.
**E2. Demand it of the comparison as a whole:** for each pair at least one stream with a witness, at an `E` where a planted program that applies the new rules throughout is caught.

**Recommended: E2.** The report names, for each stream, whether it had a witness.

**A forged successor manifest**

| Forgery | Outcome |
|---|---|
| A line altered, the identity not | refused by the start |
| Another first manifest, or its version named wrongly | refused: the copy's hash or its line differs |
| A common parameter changed | refused: differs from the copy |
| Another epoch or root, altered first records, altered outputs | refused: differs from the files |
| A later image of the first run put in place (above) | refused |
| The image altered by hand, and its new root written into a manifest whose identity fits | **passes the start.** The hash guards against accident, not intent. The oracle's table at `E` differs |
| Everything altered consistently, stream included | nothing finds it. It is another year, correctly described |

## 4. Recommended First Slice

A2 for the pairs 4 to 5 and 5 to 6; B4; C3; D2; E2.

**The claim.** *A year that began under a manifest naming the older version is continued under the next one from an unconverted savepoint. Its result is the one the rules define for that change. In a change from 5 to 6 the bytes at `E` show that the older rules ran, as soon as one request stands before `E`; in a change from 4 to 5 they show it only in a stream with a witness.* Version 5's own way of changing stays, with its own claim.

**How a changed year is judged**

- *Up to and with `E`:* it equals, byte for byte and with nothing masked, a run of the old version under the first manifest.
- *After `E`:* it equals what the oracle computes from both versions and `E`.
- *After `E`, against a whole year of the new version:* only where no record before `E` is treated differently by the two. Then nothing but the 8 bytes of the tag is masked. For 5 to 6 a repeat as in N2 is excluded as well. The two may not be compared at `E` itself, where `network_next` differs in every account that has made a request.

**Invariants of version 6 in a year changed from 5 to 6**

| Invariant | In the changed year |
|---|---|
| VS1, `network_next = window_next` | Holds at every barrier after `E` as it stands, because an accepted TICK comes before the first of them. The table at `E` belongs to version 5 and is judged by its invariants |
| VS6, the counters equal the network's approvals in egress since the last reset | **Needs a bound.** The counters may be higher when a late request with a number below `window_next` at `E` stands between `E` and the first accepted TICK, until the next reset (N2) |
| VS2 to VS5 | Hold as they stand. A late repeat as in N2 leaves no approval behind, and it uses the limits without passing them |

**Texts that change.** The sentences and lines that allow only the pair 4 to 5: the page of version 5 (§9, §10), the page of version 6 (§12), the page of version 7 (§1), requirement `SWITCH-037` and the engine leaf's list of refusals; the line for VS6; the statement that nothing but the reset writes the network's bytes in a step; the list of run parameters. The page of version 6 says that an ignored TICK does nothing beyond its count and the tag; the levelling is the one exception. This landing therefore comes after the texts of versions 6 and 7 are merged.

**The generator** makes a stream for the second part that begins with the first part's records, byte for byte. In a change from 5 to 6 all answer times before `E` are 0 and all others are drawn as version 6 draws them, so version 5 rejects no record.

**What a statement shows:** nothing of this. **Room needed:** none in slots, codes or kinds; two run parameters, a manifest format, a command.

**What is left out**

- A change back to an older version. It would leave state that the older rules do not know.
- Two changes in one year. It could be added: the successor manifest can name another successor.
- A change that adds slots, and one that gives a common parameter a new value in mid-year. The first needs a conversion; the second needs a rule for each parameter.
- 5 to 7 and 6 to 7. They could be added with a rule at intake for purchases charged before `E`.

**What the neighbours need to know.** Every later area says in its own text whether a year may change into it, by the five conditions. This page needs from `stand-in-complete.md` nothing.

## 5. The Attack That Lands with It

| Edge | Cases |
|---|---|
| Place of `E` | the first barrier after a TICK; the barrier directly before and directly after the first record that only the new version knows; the day a statement is cut; for 4 to 5 inside a window; for 5 to 6 inside a window, which must be refused |
| Old numbers | N1 to N7; the first TICK ignored; two ignored TICKs; a number offered for the first time that is lower than one before `E` |
| State carried over | a request limit half used; a hold that ends in the second part; a payment that is owed; an approval whose record leg comes after `E` |
| Kill | while the first part commits `E`; after each file that the command copies; before, in and after the first TICK of the second part; at the first commit of the second part |
| Savepoints | the image of `E` damaged; an older one beside it; the later image of choice D; an image of the second part given to a start under the first manifest |
| Manifest | each row of the forgery table; a second stream without a TICK before the next CHECKPOINT |
| Old and new rules | a planted program that applies the new version throughout, for both pairs |

**What it brings to the proof.** For 5 to 6 the bytes themselves bear witness to the old rules, in ordinary generated years. And the check that keeps runs apart gets its first exception, which is the kind of place where a guard fails.

**How it could pass while the feature is wrong**

1. **The levelling is never needed.** An account's next request puts its number right, so in most streams B2 gives the same end. *Prevention:* a floor that requires, after the first TICK, a late repeat of a number from before `E` on an account without a request since, and an account that is silent to the end.
2. **The levelling hides a lost number.** *Prevention:* kills after the first TICK too, where nothing repairs it.
3. **No stream has a witness,** and the report does not say so. *Prevention:* E2 fails the comparison for a pair without one.
4. **The exception is wider than one image.** *Prevention:* the forgery of choice D is a test of its own, beside one with the right epoch and a wrong root.

Planted defects to be caught: levelling only at an effective TICK; levelling at every TICK; `network_next` lowered to `window_next`; an exception by tag alone; a start that takes the common parameters from the successor manifest without comparing them; a command that writes the manifest before the outputs.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of credit card accounts whose rules exist in numbered versions. Its results are compared byte for byte between two independent programs while one is killed and restarted at random. This page is about one year that starts under one version and goes on under the next. All questions concern the project alone; none needs a payments specialist. No choice here moves money in a generated year.

1. **May a year change from version 5 to version 6, beside the change from 4 to 5 that exists?** Recommended: yes.
   *Rests on:* choice A. *Reversing later:* cheap; the pair is refused again.
2. **For that change, is it enough to offer only savepoints at which no window is open?** Recommended: yes.
   *Rests on:* case N5; inside a window the network would approve a request that a whole year refuses. Every savepoint of a generated year qualifies. *Reversing later:* moderate; it would need a rule for the network in the open window.
3. **Is it acceptable that an old request, repeated and late in the first hour after the change, uses up part of the network's limit?** Recommended: yes, stated.
   *Rests on:* case N2. It can only lead to a refusal, and no generated year has it. *Reversing later:* moderate; only a conversion of the savepoint avoids it.
4. **Is a changed year described by two manifests, the second naming the first?** Recommended: yes.
   *Rests on:* choice C. *Reversing later:* moderate; a format that exists must stay readable.
5. **May a run accept exactly one savepoint that is not its own, the one its manifest names?** Recommended: yes.
   *Rests on:* choice D. *Reversing later:* cheap; without it there is no second manifest.
6. **Is it enough that the comparison as a whole contains a stream that exposes a program lying about its version, although no generated year of the change from 4 to 5 can?** Recommended: yes, stated in the report.
   *Rests on:* choice E. *Reversing later:* cheap.
7. **Does this land by itself, before the completed stand-in and after the texts of versions 6 and 7 are merged?** Recommended: yes.
   *Rests on:* neither page needing the other. *Reversing later:* cheap until it has landed.
