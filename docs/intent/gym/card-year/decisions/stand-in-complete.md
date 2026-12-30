---
node: card-year
---

# Decision: Stand-In Completed, and a Change of Version in a Running Year

**Status: draft for decision. Nothing described here is built, and no option is chosen until Julian chooses it.**

## 1. Context

When an issuer is down or slow, the network answers in its place, within limits, and tells the issuer afterwards. Rules version 6 defines that. It leaves three things simpler than they are:

- Its limits begin again at every midnight, however long the issuer is silent.
- An issuer that is down, a request that cannot be delivered and an answer that comes too late are one case.
- An issuer that answers too late has no answer at all. That both parties answered one request cannot happen, so no test attacks it.

A second matter belongs beside it. Rules version 5 defines how a running year changes from version 4 to version 5. It has one manifest, which names version 5 from January, and it forbids every other change. Version 6 therefore cannot begin in the middle of a year, and that the old rules ever ran is something the program says of itself.

This page takes up both. They meet in one place: the change from version 5 to version 6.

Words are used as the leaves define them: *leg*, *window*, *settlement step*, *approval*, *hold*, *decision log* in `../rules/rules-design.md` §1.1, *barrier* and *clean barrier* in its §7; *changed run*, *throughout run* and *early barrier* in `../rules/mid-year-rule-design.md`. Stand-in, its timer and its *advice* are those of rules version 6. Seven more are used here:

| Word | Meaning |
|---|---|
| Late | Of an answer: it takes longer than the timer, or never comes |
| Network's answer | What the network told the merchant for a late request: yes or no |
| Late answer | What the issuer decided on that request, when it arrives after the timer |
| Block | Up to four days in a row over which stand-in limits add up for one account |
| Stranded hold | Credit that the issuer has reserved for a purchase the network refused |
| `E` | The barrier at which a year changes its version |
| Successor manifest | The description of the second part of a changed year. It names the first part |

**What published text says**

| Source | State | What it settles |
|---|---|---|
| Transaction Processing Rules (Mastercard), edition of 9 June 2026, rule 2.2.2, global text and the addition for the United States | read as text | Below |
| The same, rule 2.3 and the definition of the Stand-In Processing Service | read as text | Below |
| The same, rule 2.4.2, global text, Europe and United States | read as text | Failures of an issuer are counted by cause |
| The same, rules 2.11, 2.11.1, 2.11.2, 2.11.4, 3.15.1 | read as text | What a merchant's side does when no answer reaches the terminal; how fast a reversal frees a hold; that a late presentment can be accepted |
| Form 041f of the same network, with the default limits; the guide whose Appendix E has the message timers | not opened. Both appear to be for members only | nothing. What would rest on them is a house rule here |
| Any other network's rules on stand-in | not opened | nothing |

In substance:

- **Three causes.** The service answers only when the issuer is unavailable, when the request cannot be delivered to it, or when it exceeds the response time (definition). An answer that comes too late sends the request to stand-in or to another provider the issuer has named (2.3).
- **Who bears it.** The issuer answers for everything the service approves (2.2.2).
- **Limits over days.** The rules call them accumulative. For a credit card in the United States they must be at or above the network's defaults, and no figure is printed. For three kinds of debit card the least permitted values are printed for days 1 to 4:

| Debit card in the United States | Least number, days 1, 2, 3, 4 | Recommended number | Least amount |
|---|---|---|---|
| standard | 4, 6, 6, 6 | 6, 12, 18, 24 | $50, $100, $150, $200 |
| enhanced | 4, 6, 6, 6 | 6, 12, 18, 24 | $100, $200, $300, $400 |
| business and professional | 4, 6, 6, 6 | 4, 6, 6, 6 | $750, $1,000, $1,000, $1,000 |

- **Causes are told apart** where performance is measured: the European text counts an issuer that signed off, one that timed out and one that malfunctioned under separate response codes (2.4.2).
- **Card checks go on.** The service must check the card validation code, the dynamic code, the authentication value and the chip's cryptogram (2.2.2).

**What was not found in these rules:** how the days of the tables are counted, when day 1 begins and what follows day 4; how an issuer learns of a stand-in answer; what happens to a late answer; which of two different answers holds. Debit cards are outside the card year, and their tables are used only for the shape of a limit that grows with the days.

Nothing on this page needs a change to the engine. That comes from reading its design (`../engine/engine-design.md`), not from a build.

## 2. Criteria

The first two are gates.

- **G1, no change to the engine** (inherited, `intake-and-settlement.md`).
- **G2, earlier versions keep every byte.** A run of an earlier version has the manifest, images and outputs it has today.
- **K1, what the rules cannot see is said.** A claim that rests on what a program says of itself is called attested, never observed.
- **K2, an attack that can fail lands with each part.**
- **K3, one outcome for every stream,** which the oracle can compute from the records and the manifests alone.
- **K4, state bounded by the run parameters.** No queue of answers under way.
- **K5, room.** A record reaches one slot, and an operator reads and writes only its own bytes.
- **K6, the thinnest complete slice.**

**The room there is.** Read from the texts of versions 5 to 7 and from the drafts of the later areas; nothing is claimed here.

| | Found free | Wanted by other areas |
|---|---|---|
| AUTH, network's zone | byte `39` | a count for limits by entry method |
| AUTH, elsewhere | `6..8`, `46..48`, `48..64` | `48..64` is held for tokens and belongs to no operator; `46..48` is in the zone of `card.limit` |
| Response codes in the log, 4 bits each | 11 to 14, when the front of the path has 8 and tokens have 9 and 10 | limits by entry method want one |
| APPROVAL `legs` | bits 6 and 7 | kinds of authorization want both |
| APPROVAL bytes | `36..40`, `40..48` | several areas |
| Record kinds | from 12 on, after stand-in, reversal, disputes and refunds or tokens | several areas |
| STATEMENT | not looked for; nothing is needed | |

## 3. The Choices

### Choice A. How do the limits add up over the days?

The default limits of version 6 are $200 for one approval, and $500 and 5 approvals for a day. All are house values.

**A1. Each day by itself.** Version 6. Both counters go to 0 at every step that closes a day.

**A2. A block of days.** The first approval by the network opens a block and is on its day 1. The counters run through the block. Each closed day moves it on by one, and each day has its own limit for the *total so far*. The close of day 4 ends the block, and the next approval by the network opens a new one. An issuer that answers in between changes nothing.

**A3. The last days, always.** On any day, what was approved today, in the last two days, the last three and the last four must each be within its limit.

**A4. As long as the silence lasts.** As A2, but an answer in time ends the block at once, and after day 4 the limit of day 4 stays until such an answer comes.

| | A1 | A2 | A3 | A4 |
|---|---|---|---|---|
| AUTH bytes beside those of version 6 | none | the day of the block, 0 to 4: three bits | a sum and a count for each of four days, 20 bytes in place of 5. Not there | three bits |
| Records, codes | none | none | none | none |
| Parameters | two | eight: a sum and a number for each day | eight | eight |
| Attack | every counter is 0 in every image of a well-formed run | counters above 0 at midnight barriers; a day lost or counted twice | the same, with more to lose | the same, and answers in time that end the block |
| Engine | as it is | as it is | as it is, but no room | as it is |

**The same requests under each option.** For A2 to A4 the limits are $500, $750, $750, $750 and 5, 8, 8, 8 approvals; choice B is about these figures. The amounts are requests that the network must answer, in order. The issuer answers nothing unless the case says so.

| Case | A1 | A2 | A3 | A4 |
|---|---|---|---|---|
| L1. One day: $200, $200, $150 | $400 | $400 | $400 | $400 |
| L2. Four days, each $200, $200, $200 | $400 a day, **$1,600** | $400, $200, 0, 0: **$600** | $600 | $600 |
| L3. Four days, each six of $10 | five a day, **20 approvals, $200** | 5, 3, 0, 0: **8 approvals, $80** | 8, $80 | 8, $80 |
| L4. One day, $200 four times, and after each the issuer answers one small request in time | $400 | $400 | $400 | **$800** |
| L5. Day 1: $200, $200. Day 2: one answer in time. Day 4: $200, $200 | $800 | **$600** | $600 | **$800** |
| L6. Day 1: $200, $200. Then nothing until day 5: $200, $200 | $800 | $800 | $800 | **$600** |
| L7. Day 1: $20. Day 4: $200 four times. Day 5: $200 three times | 0 on days 2 and 3, $400, $400: **$820** | $600 on day 4, $400 on day 5: **$1,020** | $400, $200: $620 | $600, 0: $620 |
| L8. Ten days, each $200, $200, $200 | **$4,000** | $1,800 | $1,800 | $600 |

What the cases show:

- **L2 and L8 are why to do it.** Under A1 a long outage lets one account take $400 or more every day. Nobody has looked at whether it can pay.
- **L4 speaks against A4.** An issuer that is slow, and not down, answers every second request in time. Each such answer opens the limits afresh, so on the worst day there is no limit at all.
- **L7 speaks against A2.** Room that a quiet first day left is still there on day 4, and a new block follows directly. On two such days A2 allows more than A1, at most $1,250 less one cent against $1,000. Over any four days in a row it allows less than $1,500 against $2,000.
- **A3 has neither fault,** and there is no room for it.

**Recommended: A2.** The printed tables have days 1 to 4 and no word on where day 1 begins. That it begins with the first approval, that the days are those of midnight UTC, and that a block runs on when the issuer is back are house rules.

**Where the three bits go.** Byte `39` would hold them. It is the last free byte of the network's zone, and the draft for limits by entry method needs a count there. The number of approvals fits in five bits if its limit is at most 31; the highest number in the printed tables is 24. Then one byte, `38`, holds both, and `39` stays free. That is recommended, unless `39` is left over.

### Choice B. What are the figures?

**B1. Growing with every day,** as the printed amounts for standard and enhanced debit cards do: $500, $1,000, $1,500, $2,000.
**B2. One step up, then level,** as all three printed rows of least numbers do, and the amounts of the business row: $500, $750, $750, $750, and 5, 8, 8, 8 approvals.

| Case | B1, with 5, 8, 8, 8 approvals | B2 |
|---|---|---|
| L1 | $400 | $400 |
| L2 | $400, $600, $400, $200: $1,600 | $600 |
| L3 | 8 approvals, $80 | 8 approvals, $80 |
| Four days, each $200, $200, $100 | $500, $500, $400, 0: $1,400 | $500, $200, 0, 0: $700 |

In B1 the amounts of a four-day outage come to what version 6 allows, and only the number restrains. **Recommended: B2.** Both are settings of a run, so a specialist's figures can replace them without a new version.

### Choice C. Are the three causes told apart?

For the issuer, "down" and "not delivered" are the same: it never saw the request and holds no opinion. "Too late" is different: it saw the request, decided, and may have reserved the credit.

**C1. One case,** as in version 6.
**C2. Two outcomes.** Either no answer ever comes, whatever the reason, or a late answer comes (choice D). No field names the cause; the stream shows it by the presence of that record.
**C3. Three causes on the wire.** Two values of the request's answer time are set aside for "down" and "not delivered".

C3 costs no byte in a slot, and changes no outcome against C2: no balance, hold or decline could tell the two causes apart. A test could only check that a label was copied. **Recommended: C2.** It would be worth taking up again if the card year measured an issuer's failure rate, where causes count (2.4.2).

### Choice D. Is the late answer a record of its own?

**D1. No late answer.** Version 6.

**D2. Inside the request.** When the request says that the issuer takes longer than the timer but does answer, `card.issuer` also takes its own decision at once and keeps it. No new record.

**D3. A record for the late answer.** One new kind, addressed to the account. It repeats the payload of the request, and stands in the stream where the answer arrives. It does not say yes or no: `card.issuer` decides when it reads the record, from its books at that moment. So the verdict is worked out by the pipeline and the oracle, and is not written by the generator.

**D4. The whole race.** The request only leaves a mark. An answer record and a timer record follow, and whichever stands first in the stream is the answer that the merchant gets.

| | D1 | D2 | D3 | D4 |
|---|---|---|---|---|
| Record kinds | none | none | one | two |
| Response codes in the log | none | two | two | at least one, for "waiting" |
| Slot bytes | none | none | none | a request can wait across a settlement step, which empties the log. So a second log is needed, for which AUTH has no room beside tokens |
| Records per purchase | as now | as now | one more, for a late request that is answered | two more for every request |
| What reaches the merchant | the request leg | the request leg | the request leg | the answer or timer record, so the meaning of egress changes |
| Attack | none | a repeat of the request | answer lost, repeated, before its request, across a settlement step, after the advice; other requests between request and answer | all of these, and the race itself |
| Engine | as it is | as it is | as it is | as it is, since an operator may emit the record it is reading |

D2 decides from the books at the time of the request. In D3 another purchase can have used the credit in between, and that is the disagreement worth testing. What D4 adds is the race. In a file written before the run its winner is fixed by the order of two records, which is the same comparison as that of an answer time with the timer.

**Recommended: D3.** The lateness itself is still the comparison of two numbers in the request.

**Why two codes and no second log.** Let a request be answered by the network and logged as 6, yes, or 7, no.

- The issuer's late **yes** must be remembered. It reserves credit, and a repeat must not reserve it twice. The log entry changes in place: 6 becomes "yes from both", 7 becomes "no from the network, yes from the issuer".
- The issuer's late **no** need not be. It changes nothing in any book. A repeat in the same window is refused again, because within a window the credit left of an open account only falls and its count of requests only rises.

One thing can turn a no into a yes within a window: the account opens. A repeat of the late answer after that can be answered yes, once. The outcome is defined and bounded, and no well-formed stream has it.

**What the late answer meets**

| Situation | Outcome |
|---|---|
| The entry is 6 or 7 | The issuer decides: account open, request limit, credit left. On yes the entry changes and the amount counts as reserved |
| Repeated | After a yes the entry is no longer 6 or 7: no effect. After a no: refused again |
| Before its request, or its request never existed or lost its way | No entry: no effect. If the request comes later, it is answered as if no late answer existed |
| For a request that was answered in time | No effect. The first answer stands |
| After the settlement step that closed the request's window | The entry is gone: no effect. The request goes on as in version 6. This is the price of not having a second log |
| Killed between the request, the late answer and the step | Entry and reserved sum are in one committed table |

It never goes to the merchant, never counts against the request limit again, and touches none of the network's bytes.

**The request limit is approximate here.** An account's count does not say whether a certain request was the last one within the limit or the first one beyond. So an account that stands at its limit gives a late no. The last permitted request of a cycle is thereby treated as in version 6.

### Choice E. Whose answer stands, and what does the issuer's late yes do?

The merchant has the network's answer, and the issuer answers for it (2.2.2). So the network's answer stands. The open question is what happens to the credit that the issuer reserved on its own late yes.

**E1. Nothing is reserved.** The late yes is noted, and the books stay those of version 6.
**E2. It is reserved, and nobody corrects it.** The step places the hold at once. If the network had said no, the hold runs to the end of its term.
**E3. It is reserved, and the advice corrects it.** As E2, but the network advises its refusals as well. An advice of a refusal releases the stranded hold at the next step.

An account has $500 left. `P` is the late request, `Q` a later one that is answered in time. A hold lasts 7 days.

| Case | E1 | E2 | E3 |
|---|---|---|---|
| R1. `P` $200: yes from both. `Q` $400 in the same window | `Q` approved. After the advice **$100 over the limit** | `Q` refused. One hold of $200, $300 left | as E2 |
| R2. Only $100 left. `P` $200: network yes, issuer no. `Q` $80 | `Q` approved. After the advice $180 over | the same | the same |
| R3. `P` $250: network no, issuer yes. The advice comes that evening. `Q` $400 the next day | `Q` approved | **`Q` refused, for a purchase that never took place** | `Q` approved |
| R4. As R3, but the advice is lost | `Q` approved | `Q` refused, for 7 days | `Q` refused, for 7 days |
| R5. As R3, but `Q` in the same window as `P` | `Q` approved | `Q` refused | `Q` refused |
| R6. `P` $200: yes from both, advice lost. `Q` $450 on day 2; `P` is charged on day 3 | `Q` approved. After the charge **$150 over**, and `P` is marked as charged without an approval | `Q` refused. `P` is charged against its hold, no mark, $300 left | as E2 |
| R7. As R1, but the late answer is lost | $100 over | as E1 | as E1 |
| R8. No from both | nothing | nothing | nothing |

No case touches a minimum payment or a late fee by itself: holds are on no statement. A purchase that is approved in one column and refused in another is on the statement in one of them.

E1 keeps the cardholder from the harm of R3 to R5, and gives up what the area is for: an issuer that has decided and does not act on it. E3 has a gap that E1 lacks, up to the advice, and that gap is real wherever one party reserves and another refuses. **Recommended: E3.** That an issuer reserves on its own late yes, and that a network advises refusals, are house rules; no text read here says either.

**What the advice then says.** That the network answered this request in the issuer's place. Which answer it gave is in the approval's response code, as in version 6. So one kind of record serves both, without a new byte:

| Response code of the approval | No advice yet | Advised |
|---|---|---|
| 6: network yes; issuer no or silent | waits, no hold | hold, also beyond the credit limit, as in version 6 |
| yes from both | hold | the same hold; the advice adds nothing |
| 7: network no; issuer no or silent | declined | declined |
| network no, issuer yes | hold | released, state `REVERSED` |

`REVERSED` is the state that version 7 has for a hold that ended with nothing charged and nothing left to claim, so no new state is needed. If the advice is there before the hold would be placed, none is placed. A charge for a request that the network refused is posted and marked `NO_APPROVAL`, whatever the issuer thought: the merchant had been told no. A charge for "yes from both" carries no mark, with or without an advice.

### Choice F. Which changes of version may a year make?

**F1. Only from 4 to 5,** at a barrier before the first record that the two versions treat differently. Version 6 refuses every other.
**F2. Any pair whose text defines it, at any barrier.** The outcome is defined as this: the old rules up to `E`, then the new rules on the table committed at `E`. A pair is defined when all of these hold:

1. The table has the same number and kinds of slots under both.
2. The parameters that both versions have are equal.
3. Each field that the new version adds means something true when it is 0, or a stated rule fills it.
4. The new rules define an outcome for every state the old ones can leave.

**F3. By conversion.** A program rewrites the image at `E`. That can bridge any pair. It gives up the claim that a savepoint survives a new program without conversion, which is what the change of version exists to show.

**Recommended: F2,** from an older version to a newer one, once per year in the first slice. Equality with a throughout run remains the sharpest test wherever no record before `E` is treated differently. In a year with such a record the oracle judges, which then has to be told `E` and both versions.

| Change | By the four conditions |
|---|---|
| 4 to 5 | Defined without a rule. 0 means that no request limit was set. A limit that version 4 rejected before `E` does not exist |
| 5 to 6 | Needs one rule, choice G |
| 5 or 6 to 7 | **Not defined.** Version 7 remembers which parts of a purchase it has charged. A purchase charged before `E` has none noted, so a repeat of its clearing would be charged a second time. That area would have to state a rule at intake |
| 3 to 4 | Looks possible without a rule: the time of the hold is already there, and the first day close ends every hold whose term is over. Not worked through |
| 1 to 2, 2 to 3, 7 to 8 | not judged here |
| 15 to 16, into this area | Possible, §4 |
| Any change that adds a kind of slot, such as refunds, disputes or an own slot per card number | Never, by condition 1. The slot numbers of a run follow from its parameters |

### Choice G. How does the network begin in the middle of a year?

`network_next` is the network's note of the highest request number it has seen, and `window_next` is the account's. In a whole year of version 6 they are equal at every barrier. In the image of a version 5 year the first is 0 and the second is not. The network cannot read the second: it is not its byte.

**G1. Refuse the change.** Version 6 today.
**G2. Begin at 0 and leave it.** Each account's number is right again after its next request.
**G3. Settlement levels it once.** The first accepted TICK after `E` sets each account's `network_next` to the greater of itself and `window_next`.
**G4. Convert the image** at `E`, so that the numbers are equal from the first record on. This is F3 for one field.

Request numbers up to 39 were used before `E`. "Late" means that the network answers. Limits: $500 for the day.

| Case | G2 | G3 | G4, and a whole year of version 6 |
|---|---|---|---|
| N1. The next request is number 40, in time | right at once | right at once | right |
| N2. In the first window after `E`: an old request, number 37, $200, repeated and late; then 40, 41, each $200, late | 37 has no effect for the merchant but uses up $200. 40 approved, **41 refused** | the same as G2 | 37 refused and not counted; 40 and 41 approved |
| N3. The same after the first step | **41 refused** | 40 and 41 approved | 40 and 41 approved |
| N4. The account makes no more requests | the numbers differ to the end of the year | equal from the first step on | equal |

No old request is ever approved twice: the account's own number is right, and drops the repeat whatever the network says. What is left under G3 is N2. It needs a repeat of an old request, late, within one window, which no well-formed stream has. The error is on the side of a refusal and ends with the counters.

**Recommended: G3.** The step recognises that it is the first of the second part by the tag in the WORLD slot, which is still that of the first part (choice H). So the rule reads the table and the run's constants, as a settlement handler must, and it acts once. A rule that levelled the numbers at *every* step would also repair a program that loses them at a restart, and would hide the fault. G3 therefore needs the successor manifest.

**What holds, and from where.** From `E` on, `network_next <= window_next` holds at every barrier. From the first barrier after the first accepted TICK of the second part, they are equal, as in version 6. Nothing is asked of the state at `E` beyond what version 5 guarantees: that the network's bytes are 0 and that no request number below `window_base` is decided again. Everything that carries an answer time above 0, and every advice, was a dead letter before `E`.

### Choice H. What makes the change visible?

**H1. One manifest for the year,** which names the new version from January. This is version 5's way. Two forgeries pass it: evidence written by hand without running anything, and a program that applies the new rules where the bytes cannot tell and says it applied the old.
**H2. One manifest with a line** that names `E` and both versions.
**H3. A successor manifest.** The first part is a run of the old version with a manifest that knows nothing of a change. A second manifest names the first.

| | H1 | H2 | H3 |
|---|---|---|---|
| Is the change part of the input? | no, an option of a command | yes | yes |
| Can the first part hold a record that only the new version knows? | no, the change would be refused | yes | yes |
| Was the change unknown when the first part ran? | no | no | yes |
| Files | as now | a new line | a new form of manifest; the streams share a beginning |
| Guard against foreign images | unchanged | unchanged | **its first exception**, which needs its own attack |
| Comparison with a throughout run | nothing masked | the 8 bytes of the tag masked | the same |
| Engine | as it is | as it is | as it is: the check is the card year's own |

**Recommended: H3.**

**What a successor manifest holds**

| Content | Why |
|---|---|
| Identity and rules version of the first manifest | which run it continues |
| Epoch `E` and the state root of its image | which savepoint |
| Number of records up to and with the CHECKPOINT of `E`, and their SHA-256 | that the second stream begins with what the first run read. The engine looks for the CHECKPOINT in the file it resumes on, so the second file must hold the first part's records |
| Lengths and SHA-256 of egress and dead letters at `E` | that the outputs of the first part were not touched |
| Its own version, the parameters that version adds, length and hash of its whole stream, its own identity | as in every manifest |

**Who writes it.** A command of the card year, given the directory of the stopped first run and the new stream. It reads the newest savepoint, checks everything in the table above against the files, copies image and outputs into a new directory, and writes the manifest last. If it is killed before that, the new directory has no manifest and is no run. The first directory is only read. `E` is the newest savepoint of the first run; a year cannot be continued from an older one.

**What a start accepts.** An image with the run's own tag, as now. An image with the first part's tag only in two cases: it is that of `E`, with the state root named; or it is later than `E` and no accepted TICK stands between, because the tag changes only at a TICK. An older image of the first part may lie beside it and is never resumed. If the image of `E` is damaged and only the older one is left, the start refuses, and the way out is to run the first part again under its own manifest.

**A forged successor manifest**

| Forgery | Found by |
|---|---|
| A line altered, identity not | the start: the identity does not fit |
| Another first run, epoch, state root, or altered records or outputs before `E` | the start: it compares each with the files |
| The first part's version named wrongly | not by the start. The oracle: it applies the named version to the first part, and its table at `E` differs where a record tells the versions apart |
| Image altered, and its new state root written into a manifest with a fitting identity | not by the start: the hash guards against accident and not against intent. The oracle, or a repeat of the first part, whose root differs |
| Everything altered consistently, stream included | nothing. That is a different year, correctly described |

**Which of the two forgeries it closes**

- *The program that lies about its version:* closed, where the first part holds a **witness**, a record that the two versions treat differently. An example is a request limit in a version 4 part. The old rules write it to the dead letters, the new ones do not. The bytes at `E` then show which rules were applied. Without a witness the change is as invisible as before, so the comparison must demand one and count it. A program that applies the old rules only to the witness still passes; then its output is what the old rules give, and bytes can show no more.
- *Evidence written by hand:* narrowed, not closed. Anyone can recompute the outputs, so false results show. That processes were started, killed and resumed as reported remains attested, until somebody repeats it.

### Choice I. What about card checks during stand-in?

Rule 2.2.2 wants them made there too. Once the front of the path exists, `card.edge` checks what the card presented before the network's operator reads the record, and hands the result on in its scratch byte.

**I1. Leave it.** The network answers without looking at the result.
**I2. One line:** a late request whose check failed is refused, with the code of that area, and is not counted in the limits.

**Recommended: I2.** It costs no byte, code or record. It belongs into whichever text comes later, and needs saying only if the text of the front of the path does not already say it. Limits by how the card was read are the subject of another draft.

### Choice J. One landing or two?

**J1. One,** all of it as one rules version.
**J2. Two.** The change of version (F, G, H) and the completed stand-in (A to E, I) land separately.

The change of version is no rule about money. It needs versions 4, 5 and 6 and nothing after them, and adds no rules version: it changes how a run is described and started, and has one rule for the first step of a second part. The completed stand-in is a rules version and stands on the version before it. **Recommended: J2,** the change of version first, as soon as version 6 is built.

## 4. Recommended First Slice

**Landing 1, the change of version:** F2, G3, H3, for the pairs 4 to 5 and 5 to 6.

- A manifest form for a second part, a command that writes it, and the exception in the check of images.
- Version 5's own form of the change stays as it is, with its claim. The new form makes the stronger one: *a year begun under a manifest that knows no other version is continued under the next one, without conversion of its savepoint, and its bytes show that the old rules ran up to the change.*
- The generator makes a second stream that begins with the first part's records, byte for byte. In a change from 5 to 6 answer times above 0 begin after `E`.
- Requests: none to the engine, no slot byte, no record kind.

**Landing 2, a rules version, expected to be 16:** A2, B2, C2, D3, E3, I2.

| Record | Addressed to | Payload |
|---|---|---|
| Late answer, one new kind | AUTH | that of the request it answers |
| `ADVICE`, as in version 6 | APPROVAL | unchanged; now also sent for refusals |

**Intake of a late request.** As in version 6, with these limits: let `d` be the day of the block, and 1 when there is none. The network approves when the amount is within the limit for one approval, and the running sum and number stay within those of day `d`. An approval with no block open opens one.

**Settlement**

- A step that closes `k` days moves an open block on by `k`. Beyond day 4 the block ends, and sum, number and day become 0. This replaces the daily reset.
- The confirm rule follows the table of choice E.
- The issuer's late yes counts among the approvals of its window, wherever the window's reserved sum is compared with the approvals.

**Invariants**

- Sum and number are within the limits of the block's day. The day is 0 exactly when the number is 0.
- From the approvals alone: replaying the blocks over the network's approvals of an account breaks no limit. This check does not read the counters.
- In a well-formed stream, an approval with a yes from the issuer beside the network's answer has a late answer in the ingress.
- That both counters are 0 after every midnight, an invariant of version 6, no longer holds.

**What a statement shows.** Nothing new. A purchase is on it when it is charged, whoever approved it, as today. No byte of STATEMENT is needed.

**Changing into this version in a running year** is possible under choice F, if the version before has the same slots. The new day of the block is 0 at `E` while the counters may not be; read as day 1, that is a true statement. Both log codes are absent at `E`. In a comparison with a throughout run, the stand-in answers may differ from the first day on which a block that was open at `E` would have been on its second day or later. The first slice does not offer it.

### What is needed

| | Needed | Alternative |
|---|---|---|
| Record kinds | one | — |
| Response codes in the log | two of 11 to 14 | — |
| AUTH | three bits: in byte `38`, with the number of approvals held to 31 | byte `39` |
| APPROVAL, LEDGER, STATEMENT, WORLD, `legs`, `flags` | none | — |
| Run parameters | six more: sum and number for days 2, 3 and 4 | — |
| Operators, masks, chain | unchanged | — |

### What the neighbours need to do, and what is needed from them

The numbers are the versions in which the areas are planned.

| Area | Need |
|---|---|
| Request limit (5) | Its operator, on a late answer, says whether the account stands at its limit, and counts nothing |
| Stand-in (6) | The daily reset and the table of the confirm rule hold for versions 6 to 15. An advice for a refusal, without effect there, may occur |
| Reversal and parts (7) | A reversal of a stranded hold ends it like any other. An approval that ends by the advice of a refusal takes state `REVERSED` |
| Interest (8), refunds (9), credit balance, second rate | Nothing. They read what is charged, not how it was approved |
| Front of the path (10) | The late answer carries the same proof of the card as its request. Its check must not take that for a second use of the proof |
| Disputes (11) | A charge marked `NO_APPROVAL` after a refusal by the network is one the merchant had no answer for, although the issuer had said yes |
| Tokens (12) | A late yes takes from what is left on a virtual card, and the release of a stranded hold gives it back, or the text says that it does not |
| Kinds of authorization (13) | The term of a hold placed on a late yes begins with the step that places it. If an extending request is answered late, the area says which hold the late yes concerns |
| Limits by entry method (17) | Whether they grow over a block or stay daily. Byte `39` of AUTH is wanted there |

### What is given up

- **The race in time.** That an answer is late is still read from a number in the request. Two records never compete for being first (D4).
- **A late answer across a settlement step** has no effect. Real issuers would still act on it. It could be added with a second log, once AUTH has eight free bytes.
- **A late no leaves no trace** in the table. It could be shown with two more response codes.
- **The cause of a silence** is not told apart, and no failure rate is measured. Both can be added.
- **Limits by kind of merchant**, blocks on ranges of cards, another provider in the network's place, a refusal because of fraud seen on many cards. Each is an area of its own, and could be added.
- **A merchant that gets no answer and takes its request back.** Rule 2.11.4 has it. The card year's merchant always gets an answer.
- **A lost advice stays lost.** For a refusal its harm is now bounded by the term of the hold. A daily list from the network that repairs it could be added.
- **A year with two changes,** a change that adds slots, a change back to an older version, and new values for a parameter in mid-year. The first and last could be added. A change that adds slots needs a conversion of the image. A change back would leave state that the older rules do not know.

## 5. The Attack That Lands with It

**Landing 1**

| Edge | Cases |
|---|---|
| Place of `E` | the first barrier; the last before the first record that only the new version knows, and the first after it; in the middle of a window; on the day a statement is cut |
| Witness | none; one directly before `E`; one directly after |
| Kill | while the first part commits `E`; in each step of the command that writes the successor; before, during and after the first TICK of the second part; at the first commit of the second part |
| Images | the image of `E` damaged with an older one beside it; an image after `E` without a TICK between, which must be accepted; the same with an altered root; an image of a third run |
| Manifest | each forgery of choice H |
| Old numbers (5 to 6) | cases N1 to N4 |

**Landing 2**

| Edge | Cases |
|---|---|
| Block | L1 to L8; first approval in the last second before midnight and the first after it; a step that closes two days, and five; the first request at the limit of each day and one cent above |
| Late answer | lost; repeated in the same and in a later window; before its request; in the last place before a step and the first after it; for a request answered in time; for no request |
| Credit | `Q` between `P` and its late answer, using the credit exactly, and one cent more; `Q` after it |
| Advice of a refusal | before the late answer; in its window; days later; lost; after the hold has expired; repeated |
| Disagreement | R1 to R8 |
| Kill | after a commit with a block on day 3; between network's answer, late answer and advice; while a stranded hold stands |

**What it brings to the proof.** Version 6 has a blind spot: in a well-formed stream every barrier follows a midnight reset, so all images hold counters of 0, and a program that never saves them passes a year of kills. With a block the counters stand above 0 at ordinary midnight barriers. Credit is reserved by one party and released by a message of another, and a restart can fall between. And the change of version stops being a claim of the program about itself.

**How it could pass while the feature is wrong**

1. **No block ever reaches day 2.** If silences are shorter than a day and most accounts make few late requests, a daily reset gives the same answers. *Prevention:* a floor that requires, for each of days 2, 3 and 4, a compared barrier on which a block stands on it, and a request that the block refuses and a daily reset would approve.
2. **The late answer never matters.** An issuer with credit to spare says yes, the advice follows, and the table ends as in version 6. *Prevention:* floors for a `Q` that is refused only because of a late yes, for a stranded hold at a barrier, and for one whose release lets a purchase through.
3. **The old rules never ran.** Without a witness every comparison passes. *Prevention:* the comparison fails, and does not merely note it, when the first part has none, and one planted program applies the new rules throughout.
4. **The first step hides a lost number.** A program that loses `network_next` at the restart on `E` is repaired by G3. *Prevention:* kills after the first step as well, where nothing repairs it.
5. **Pipeline and oracle share a misreading of day 1.** *Prevention:* L1 to L8 as worked examples, written before either program.

Planted defects to be caught: a block that moves by one at a step that closes two days; a block that an answer in time ends; day 4 that never ends; a late yes that reserves twice; a late yes that is sent to the merchant; a late answer that counts against the request limit; an advice of a refusal that releases a hold twice; a start that resumes the older image of the first part; a tag exception that accepts any image of the first part.

## 6. What Only Julian Can Decide

For a reader who does not know the project: the card year is a simulation of US credit card accounts with invented data, invented issuers and one set of rules. Messages are handled as they come, and once an hour a *settlement step* posts purchases and payments, and at midnight closes the day. When an issuer does not answer a purchase request within 2 seconds, the network answers for it, blind to the account's credit, up to fixed limits, and sends the issuer an *advice* later. Results are compared byte for byte between two independent programs while one of them is killed at random, so every case needs exactly one answer. Rules are added in numbered versions, and an old version never changes. "Reversing later" therefore means a new version, and what is named is its extra cost. Questions 1 to 10 are for a payments specialist; 11 to 15 concern the project alone.

1. **Do the network's limits for one account add up over up to four days, instead of starting afresh each midnight?** Recommended: yes.
   *Rests on:* rule 2.2.2, whose tables for US debit cards run over days 1 to 4. For credit cards no figure is printed. *Reversing later:* cheap in the layout. The daily rule cannot be had back by a setting, so it needs a version.
2. **Do the four days begin with the first purchase the network approves for that account, and run on even if the issuer is back in between?** Recommended: yes.
   *Rests on:* a house rule; the text does not say where day 1 begins. If an answer in time ended the count, an issuer that is slow and not down would have no limit at all (case L4). A count over the last four days, at every moment, would be better and has no room. *Reversing later:* moderate; no byte, other results.
3. **After the fourth day, does the count start afresh, even if the issuer is still silent?** Recommended: yes.
   *Rests on:* a house rule. The tables end with day 4. The other reading, nothing more until the issuer is back, is safer for the issuer and harder on the cardholder (case L8: $1,800 against $600 in ten days). *Reversing later:* cheap.
4. **Are $500, $750, $750, $750 and 5, 8, 8, 8 approvals sensible totals for days 1 to 4?** Recommended: yes.
   *Rests on:* nothing for the figures. The shape, one step up and then level, is that of the least numbers in all three printed debit tables. *Reversing later:* cheap, they are settings.
5. **Is it enough to tell "no answer ever came" from "the answer came too late", without separating an issuer that is down from a request that could not be delivered?** Recommended: yes.
   *Rests on:* our reasoning that the issuer knows nothing of the request in both. The rules name three causes, and one region counts some of them separately. *Reversing later:* cheap.
6. **When the issuer's own answer arrives after the network has answered, does the network's answer stand in every case?** Recommended: yes.
   *Rests on:* rule 2.2.2, by which the issuer answers for what the service approves, and on the fact that the merchant already has an answer. The case of two different answers is not in the text that was read. *Reversing later:* expensive.
7. **If the issuer's late answer was yes, does the issuer reserve the credit from that moment, before it hears what the network answered?** Recommended: yes.
   *Rests on:* a house rule. We assume that the issuer does not know that it was too late. Without the reservation it can lend the same credit twice (case R1). *Reversing later:* cheap in the layout, costly in results.
8. **If the network had refused that purchase, does the reserved credit stay blocked until the network's message arrives, and for the full seven days if that message is lost?** Recommended: yes.
   *Rests on:* a house rule. This is the case that hurts a cardholder: credit is blocked for a purchase that never took place (R3 to R5). *Reversing later:* cheap in the layout.
9. **Does the network tell the issuer about purchases it refused, and not only about those it approved?** Recommended: yes.
   *Rests on:* a house rule; nothing read here says how an issuer learns of either. Without it, question 8 always means seven days. *Reversing later:* cheap.
10. **Is a purchase whose card check failed refused by the network as well, when it answers for the issuer?** Recommended: yes.
    *Rests on:* rule 2.2.2, which requires these checks in stand-in. *Reversing later:* cheap.
11. **Is the late answer a message of its own, although "too late" is still decided by a number in the request and not by a race of two messages?** Recommended: yes.
    *Rests on:* a run being a function of a file that is complete before it starts. The full race costs two kinds of message, room that is not there, and a new meaning of the output. *Reversing later:* expensive.
12. **Does a late answer have no effect when the next settlement step, which can be seconds away and is at most an hour away, comes before it?** Recommended: yes, stated.
    *Rests on:* room alone. *Reversing later:* moderate; it needs about eight bytes per account.
13. **May a year change from version 5 to version 6, with the network taking over the account's request numbers at the first settlement step?** Recommended: yes.
    *Rests on:* cases N1 to N4. *Reversing later:* cheap.
14. **Is a changed year described by two manifests, the second naming the first, so that the check against foreign savepoints gets one exception?** Recommended: yes.
    *Rests on:* choice H. It is the only form in which the first part did not know of the change. *Reversing later:* moderate: a manifest form that exists must stay readable.
15. **Do the change of version and the completed stand-in land separately, the change first?** Recommended: yes.
    *Rests on:* neither needing the other. *Reversing later:* cheap until the first has landed.
