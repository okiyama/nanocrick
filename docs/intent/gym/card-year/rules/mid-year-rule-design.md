---
parent: rules
prefix: NC-GYM-CARD-RULES-LIMIT, NC-GYM-CARD-RULES-SWITCH
---

# rules — A Request Limit Added to a Running Year (rules version 5)

Parent: `rules-design.md`, which this document extends and whose terms it uses
Stands on: `approval-life-design.md` (rules version 4)
Specs: `mid-year-rule-specs.md` (`NC-GYM-CARD-RULES-LIMIT`, `NC-GYM-CARD-RULES-SWITCH`)
Examples: `mid-year-rule-examples.md`
Decision: `../decisions/mid-year-rule.md`

## 1. Context

Version 5 is version 4 and a **request limit**: an account may have a limit on the number of authorization requests it can make in one statement cycle. The rule is small. What the area is for is the second half of this document. A savepoint written under version 4, in the middle of the year, is continued under version 5, which keeps state that version 4 does not know, and the outcome does not show where the change took place.

Version 5 adds one record kind, three fields in bytes that no earlier version uses, one response code, one test in the credit decision and one write at the cycle close. It adds no run parameter, no slot, no state of an approval and no flag. "Version 5" as a mark means every run with `R >= 5`, as `rules-design.md` §1 says for the other versions. Below it none of this exists, and every output is what `rules-design.md` and `approval-life-design.md` give.

A run with `R = 4` and one with `R = 5` over the same stream, with the same `RUN_TAG` and the same other parameters, do not differ at all when the second accepts no `LIMIT_SET`. A limit that never declines a request changes the bytes 40 to 45 of AUTH and nothing else (example Y13).

This document is written at the level of the rules. It names no operator and no command, and does not say how a program finds its state again. That is `../engine/engine-design.md`.

## 2. Terms

| Term | Meaning |
|---|---|
| Request limit | The greatest number of an account's requests that can be within the limit in one cycle; 0 means that the account has none |
| Limited account | One whose `request_limit` is not 0 |
| Within the limit, refused by the limit | The two results of the limit test (§5.2) |
| Claimed bytes | Bytes 40 to 45 of every AUTH slot |
| Version before | Rules version 4. The change of this document, under one manifest, is defined between versions 4 and 5 and between no others |
| Early barrier | A barrier before which no `LIMIT_SET` stands that version 5 accepts. In a stream without one every barrier is early |
| Offered barrier | A barrier before which no record stands whose status byte is `0x01` and whose kind is 6, whatever becomes of it. Every offered barrier is early. An early one is not offered when a `LIMIT_SET` that fails a check stands before it |
| Life | One process, from its start or its resumption until it stops or is killed. It applies one version |
| Throughout run | A run with `R = 5` from the first record |
| Changed run | A run that applies the records up to and including one early barrier `E` with `R = 4`, and the records after it with `R = 5` to the table committed at `E`. All other run parameters, `RUN_TAG` included, are the same in both parts, and the second part continues the outputs of the first and its last accepted epoch |

## 3. The Record and the Slot

| `category_code` | Kind | Addressed to | `primary_value` |
|---|---|---|---|
| 6 | `LIMIT_SET` (version 5) | AUTH | the request limit, a number of requests |

Its 64 payload bytes are zero. It is the issuer's own event and corresponds to no published message.

A `LIMIT_SET` that passes the host checks is dead-lettered with reason 11 and `dlq_op_index = 0`, and changes nothing, unless all of these hold: `CRC_PRESENT` is set; the timestamp lies in the range of `rules-design.md` §3.4, test 2; `domain_id` is an AUTH slot; `1 <= primary_value <= 65,535`; `secondary_value = 0`; every payload byte is zero. No slot is consulted. A `LIMIT_SET` for an account that is not open, or that already has a limit, is accepted.

Below version 5 kind 6 is unknown and is dead-lettered with the same reason and index. So a malformed `LIMIT_SET` has the same outcome under every version, and only an accepted one tells version 5 from version 4.

**AUTH** gains three fields. No other field changes its place, its owner or its meaning.

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 40 | u16 | `request_limit` | I | version 5: the request limit; 0 when there is none |
| 42 | u16 | `cycle_requests` | I, S | version 5: requests taken as within the limit since the account's last cycle close, or since the limit was set when that is later |
| 44 | u16 | `limit_next` | I | version 5: one more than the highest request number tested against the limit; 0 before the first |
| 46 | 2 × u8 | reserved | — | |

Bytes 40 to 47 of APPROVAL stay reserved, and up to version 7 those of LEDGER do too; in version 8 these hold the sum of the daily balances (`interest-design.md` §4). The limit writes on AUTH alone. A program in which one component may write bytes 40 to 47 has that permission for a slot of every kind, so nothing in the permission keeps the limit off a LEDGER slot. It has to be tested.

Request numbers end at 65,534, so `limit_next` is at most 65,535 and no field wraps.

## 4. Setting the Limit

`LIMIT_SET` on the AUTH slot of account `a`:

| Slot | Written | Outcome |
|---|---|---|
| `request_limit = 0` | `request_limit = primary_value` | dropped |
| `request_limit` is not 0, whatever the record's value | nothing | dropped |

The limit holds from the next record on. Requests made before it are not counted, also those of the same window and the same cycle.

## 5. A Request on a Limited Account

### 5.1 Order

The limit test is made on every accepted `AUTH_DECIDE`, before the cases of `rules-design.md` §5.2 and whichever of those cases then applies. The cases apply unchanged. Where they ask for a response code, §5.3 gives it.

### 5.2 The limit test

Let `n` be the request number. The first row that applies decides:

| Slot | Written | Result |
|---|---|---|
| `request_limit = 0` | nothing | within the limit |
| `n < limit_next`: repeated, or overtaken by a later number | nothing | refused by the limit |
| `cycle_requests < request_limit` | `cycle_requests += 1`, `limit_next = n + 1` | within the limit |
| otherwise | `limit_next = n + 1` | refused by the limit |

The test reads the request number and the claimed bytes. It knows neither the amount, nor whether the account is open, nor the decision log.

### 5.3 The credit decision

The first test that fails gives the code:

| Order | Test | Code if it fails |
|---|---|---|
| 1 | `issuer = 1 + (a mod I)` | 4 `DECLINED_NO_ROUTE` |
| 2 | `status = 1` | 3 `DECLINED_NOT_OPEN` |
| 3 | the request is within the limit | 5 `DECLINED_LIMIT` |
| 4 | `x <= open_to_buy − holds_window` | 2 `DECLINED_FUNDS` |
| — | all pass | 1 `APPROVED` |

Code 5 goes into the decision log like the other codes. The request is not emitted and adds nothing to `holds_window`.

### 5.4 Consequences

- **A request counts whatever becomes of it.** One that is within the limit and then declined for its route, its account or its amount has used one of the account's requests (example K3). So has one beyond the sixteen entries of the decision log, whose response is `UNLOGGED` (K11).
- **An overtaken request is refused.** Of the requests 1 and 0, in this order, 0 gets code 5 whatever is left of the limit (K8). Reversing the order of legs therefore cannot evade the limit. Without a limit, 0 is decided on its amount.
- **A leg repeated after it was tested has no second effect.** The test refuses it, and the case it then meets writes nothing, because its log entry is taken or its number is below `window_base` (K7, K18).
- **A request decided before the limit counts when its leg is repeated after it.** `limit_next` is 0 when the limit is set, and the claimed bytes cannot show what was decided before. Each repeated leg whose number is not below `limit_next` uses up one request and has no other effect. Three such legs in ascending order use up a limit of 3, and the account's next new request is refused (K15). In descending order only the first of them counts.
- **Numbers left out are not counted.** After request 3 alone, `cycle_requests` is 1 and `limit_next` 4 (K9).

## 6. Settlement

**Cycle close.** With the writes of `rules-design.md` §6.4, a cycle close of account `a` sets `AUTH.cycle_requests` to 0, whether or not the account has a limit. It leaves `request_limit` and `limit_next`. A step that closes two cycles does so twice. Nothing else in a settlement step changes a claimed byte: not the window close, not a closed day that is another account's cycle day, not a due test, not an expiry, not an ignored TICK.

- The reset stands in the step, so what decides the cycle of a request is its position. Requests of the window that ends at the midnight after the cycle day belong to the closing cycle, as postings do (K22, K23).
- An account that is not open closes no cycle and is never reset (K26).
- After an account's last close of the range the count runs to the end of the range (K27).
- An approval that is cleared or expires gives no place back. The count does not fall before the cycle closes (K30).

**Code 5 in the other rules.** The window close copies it to `APPROVAL.response`. The confirm rule treats it like any code but `APPROVED`: `state = DECLINED`, no hold, and so no term that could run out. A clearing for such a request is posted in full with `NO_APPROVAL`, as for every declined request (K20).

The limit, the count and the refusals stand on no statement.

## 7. Invariants

V1 to V30 hold in version 5 as `rules-design.md` §7 and `approval-life-design.md` §6 state them. V13 then leaves out the claimed bytes and covers bytes 6 to 7, 32 to 39 and 46 to 63 of AUTH. Five are new. All hold at every barrier of every stream.

| Id | Read from | Invariant |
|---|---|---|
| VL1 | one table | An AUTH slot with `request_limit = 0` has `cycle_requests = 0` and `limit_next = 0` |
| VL2 | one table | `cycle_requests <= request_limit`, `cycle_requests <= limit_next` and `limit_next <= window_next` |
| VL3 | one table | Where `approval(a, n).response` is 5, and where log entry `n − window_base` of account `a` is 5: the account is limited, its `status` is 1, and `n < limit_next` |
| VL4 | two tables | From any barrier to any later one a `request_limit` that is not 0 does not change; `limit_next` does not fall; and `cycle_requests` does not fall while the account's `cycles_closed` is the same |
| VL5 | one table and the ingress before the barrier | `request_limit`, `limit_next` and `cycle_requests` are what the account's records give (below) |

**VL5 in full.** Take the accepted `AUTH_DECIDE` records of account `a` that stand after its first accepted `LIMIT_SET` and before the barrier. `request_limit` is the value of that `LIMIT_SET`, or 0 when there is none. `limit_next` is one more than the greatest request number among them, or 0 when there are none. Call one of them *counting* when its number is greater than that of every one of them before it. `cycle_requests` is the lesser of `request_limit` and the number of counting ones after the last step that closed a cycle of the account, or of all counting ones when no step has. That step is the first effective TICK on the day `cut_day` of the account's last statement.

A checker names VL4 and VL5 as skipped when it lacks the earlier table or the ingress. In a run with `R <= 4` it neither evaluates nor names VL1 to VL5, and a claimed byte that is not 0 violates V13 alone. In a run whose version changes, a table is judged by the version of the life that committed it. A claimed byte that is not 0 at `E` could satisfy VL1 to VL3, and it violates V13. VL5 holds in a changed run as well.

**What they do not show.** VL1 to VL4 do not see a count that is too low in one table: a program that forgets the count satisfies VL1 to VL3, and VL4 sees only a fall between two tables. VL5 sees it. The wrong programs below satisfy all of V1 to V30 and VL1 to VL5. The comparison with the oracle finds them, and the examples named state the right values:

| Wrong program | Examples |
|---|---|
| An overtaken request is taken as within the limit and not counted | K8, K31 |
| The amount is tested before the limit, so a refused request that also lacks the funds has code 2 | K4 |
| A request refused by the limit leaves no entry in the decision log, and gets `UNLOGGED` | K1, K4 |
| A request refused by the limit gets the code of a lack of funds | K1, K4 |
| A second `LIMIT_SET` of an account is dead-lettered | K19 |
| A `LIMIT_SET` with the value 0 is accepted | K28 |

No invariant reads which decline code stands on an approval, at any version, except that VL3 asks a code 5 for a limit.

## 8. What Versions 3 and 4 Leave in the Table

At an early barrier the table holds everything the earlier versions keep, and version 5 goes on with it by their own rules. No field changes its meaning at the change, and no value is computed again.

| Left by version 4 at `E` | Bytes | What version 5 does with it | Examples |
|---|---|---|---|
| An open hold that is cleared later | APPROVAL `state`, `hold`; LEDGER `confirmed_holds` | releases it when the clearing is posted | Y1, Y2 |
| An open hold that nothing clears | APPROVAL `state`, `settled_s` | ends it when its term has run out. The term runs from the step that confirmed the hold under version 4, not from the change | Y9 |
| A late clearing | APPROVAL `state` 4 `EXPIRED` | posts it in full with `AFTER_END`, whichever version ended the hold | Y9 |
| A statement whose due day lies after `E` | STATEMENT `minimum_due`, `due_day` | closes the day, makes the due test and charges the late fee | Y10 |
| A late fee charged and on no statement yet | LEDGER `past_due`, `cycle_late_fee` | puts it on the next statement and into the minimum payment | Y11 |
| A late fee on a cut statement | STATEMENT `late_fee` | reads it when it decides between the first and the repeat amount | Y16 |
| A payment number that is owed | LEDGER `payments_owed`, `payment_next` | takes the payment when it comes, once | Y12 |
| Decisions of a window that has not ended | AUTH `decision_log`, `holds_window` | settles them as its own | Y5 |

A `LIMIT_SET` changes nothing about any of these. An account's requests under version 4 are not counted, and its holds, fees and payments do not matter to the limit.

## 9. The Claim

**R4.** *A savepoint committed at an early barrier by a program that applied version 4, in a run whose manifest names version 5, can be continued under version 5, which keeps state of its own in bytes no earlier rule uses, and without any conversion. The table at every barrier, the whole of egress and the whole of the dead letters are those of the throughout run, whichever early barrier was chosen, and also when either part is killed and resumed. That version 4 ran before the barrier is attested by the record of each life; the bytes compared do not show it.*

### 9.1 Why the rules give it

1. **Before the first accepted `LIMIT_SET`, versions 4 and 5 have the same outcome.** Both dead-letter every other record of kind 6 alike. `request_limit` is 0 in every AUTH slot, so the limit test writes nothing and refuses nothing, and test 3 of §5.3 always passes. A cycle close writes 0 over 0. Hence the table at an early barrier is the same under both, and its claimed bytes are zero.
2. **What follows a barrier depends on the table committed there, the run parameters, the records after it and the last accepted epoch, and on nothing else.** The version is not in the table.
3. So the second part of a changed run starts from the table that the throughout run has at `E`, and applies the same records under the same rules.

The first point has a price. No byte of a table or of an output shows which version a first part applied, so a "changed run" that never applied version 4 passes every comparison of bytes. The header of a savepoint does not show it either: it holds the epoch, the offsets, the hash and the time of the barrier, and neither a rules version nor a program. That version 4 ran is therefore **attested, not observed** (§10.1, §10.5).

The equality is a fact about the rules. A run that lacks it shows a fault in a program or in the engine, never a peculiarity of the stream. It follows as well that the equality says nothing about whether the limit rule is right: two runs with the same wrong rule are equal. Only a comparison with an independent model shows that.

### 9.2 What the claim does not say

- **Not that nobody had foreseen the rule.** Version 5 is written down before the year begins, the manifest names it from the first record, and one program contains both versions. A first part written under a manifest that knows nothing of version 5 is a stronger claim, which this document does not make. It needs a second manifest that names its predecessor: `year-change-design.md`.
- **Not that a rule can be taken away.** After an accepted `LIMIT_SET`, going back to version 4 is outside the rules. The table does not prevent it: version 4 leaves the claimed bytes as they stand and enforces no limit (run N5 of example Y14).
- **Not that bytes can change their meaning,** or that the number or the kinds of slots can change.
- **Not that the old rules stay untouched.** The limit adds a test to the credit decision, a kind to the application checks and a reset to the cycle close. What needs no conversion is the state.
- **Not that history can be made up.** A count starts at 0 when the limit is set.
- **Nothing about other pairs of versions.** A change from version 3 to 5, or from 3 to 4, is not defined here, and a program refuses it (§10.3).

### 9.3 What would falsify it

Any one of these, on any stream, with `E` early and nothing masked:

| Id | Observation | What is refuted |
|---|---|---|
| X1 | A byte of a table, at any barrier after `E`, differs between the changed and the throughout run | the state was not carried whole, or the second part read something that is not in the table |
| X2 | A byte of egress or of the dead letters differs | a decision depended on where the change took place |
| X3 | A claimed byte is not 0 in the image at `E` | the bytes were not free |
| X4 | The change is refused at an offered barrier, or needs a step that converts the image | "without any conversion" |
| X5 | Two early barriers give different results | the same as X1 and X2, without a throughout run |
| X6 | A kill in either part, followed by a resume under that part's version, changes a byte | state of the rule lives outside the table |

A refusal at an early barrier that is not offered is no observation against R4. The program declines to judge the record of kind 6 (§10.3), and the change at that barrier can still be made without the refusal (example Y8).

A difference between the throughout run and the oracle does not refute R4. It refutes the limit rule as built, or the text of §3 to §6, and has to be settled first: until then R4 is shown for a rule nobody has checked.

## 10. The Comparison

### 10.1 Runs

| Id | Run | Compared with | Must be | Lines |
|---|---|---|---|---|
| T0 | The throughout run, one life from the first record to the last | the oracle: every barrier and both outputs | equal | `SWITCH-013`, `-044` |
| T1 | A changed run for each `E` tried | T0: every barrier, both outputs, the digest | equal | `SWITCH-012`, `-025`, `-028`, `-040` |
| T2 | T1 under a schedule of kills: before `E`; in the commit of `E`; while the second part restores; after the limit is set and before the next cycle close | T0 | equal | `SWITCH-014`, `-021`, `-026`, `-045`, `-046` |
| T3 | A run that changes to version 5 and back several times, each time at an offered barrier, and ends with version 5 | T0 | equal | `SWITCH-027` |
| N1 | The same stream with `R = 4` throughout | T0 | different | `SWITCH-030` |
| N2 | A changed run, killed at a barrier with a count above 0, whose `cycle_requests` is set to 0 in every image it resumes from | T0 | different | `SWITCH-031` |
| N3 | A changed run whose table is emptied at `E` | T0 | different | `SWITCH-032` |
| N4 | A run that changes at a barrier that is not early, with the refusals of §10.3 switched off | T0 | different | `SWITCH-033` |
| N5 | A run that goes back to version 4 after an accepted `LIMIT_SET`, with the refusals switched off | T0 | different | `SWITCH-034` |

T0 is one life because a loss at every restart would otherwise be in T0 as well: a program that keeps the count in memory, killed at the same barrier in all its runs, gives equal runs. Only the oracle finds that, so no comparison passes without it.

N1 to N5 show that the comparison can fail. All five are made over every stream (`SWITCH-017`). Their difference must be one in a decision: N1, N2, N4 and N5 approve a request that T0 refuses because the limit is used up, and N3 answers "not open" where T0 approves (`SWITCH-035`). Any stream with one accepted `LIMIT_SET` makes N1 and N4 differ by a dead letter, which shows nothing about the limit. An `N` run that does not differ in its place makes the comparison fail: the stream does not contain what the run is there to disturb. Example Y14 gives the first difference of each for one stream.

**Who ran version 4.** Two things speak to it, and the bytes compared do not (§9.1).

- Each life leaves a record of the executable it was started from, the version it applied, the epoch and the table it began with, and the first record it read (`SWITCH-018`). A changed run counts as one only when these records say so (`SWITCH-028`, `-041`). A run that began again at record 0 would give the right digest too.
- A record can be wrong. The first part of N4 therefore has to dead-letter the first `LIMIT_SET` that version 5 accepts, and every life of the comparison has to be started from the same executable with the same arguments, apart from the version, from where it begins and ends, from its kill, and from the directory and files of its run (`SWITCH-029`). The executable is known by the SHA-256 of its file; two builds can bear one name.

N1, N4 and N5 are changes a program refuses (§10.3), so it has one argument that switches the refusals off and does nothing else (`SWITCH-043`). Every life of a comparison gets it, also those that would not be refused. The witness N4 then differs from a changed run in its barrier alone. The refusals themselves are tested apart from the comparison (example Y15).

**Which `E`.** Over a stream of up to 92 days, every offered barrier. Over a longer one, at least the first, one in July and the last. A comparison without a year in it can pass, and then shows the claim for its own streams; the report says so, and claims the year only for a stream of at least 365 days changed in July (`SWITCH-050`). The limits of such a stream are therefore set from August on, or late in July. A long stream also has to have something to lose where it is changed. At its `E` in July it has a hold that is cleared later, a hold that runs out later and a late fee of the running cycle (`SWITCH-048`). A year without a request before the change would otherwise lend its length to the cases of a short stream. A barrier that is not clean needs a stream made for it (§10.4).

### 10.2 The stream must make it matter

At `E` the claimed bytes are zero in both runs. An equal digest therefore shows two things only: that the *old* state was carried, and that the new rule starts from zero. Whether the *new* state survives a restart is shown by T2 and by no run without a kill. Each half needs a stream in which later records depend on it.

| Floor, each at least 1 | Without it | Line |
|---|---|---|
| A hold open at `E` that is cleared after it | an image that lost its approvals passes | `SWITCH-016` |
| A hold open at `E` that expires after it | the second from which the term runs could be lost, or set again at the change | `SWITCH-051` |
| A payment owed at `E` that is taken after it | the five bits beside the sum of the window could be lost | `SWITCH-052` |
| An account with `past_due = 1` and a late fee on its ledger at `E`, whose statement is cut after `E` | the current cycle could be lost | `SWITCH-019` |
| A late fee on a statement cut before `E` that changes the amount of a later fee | the statements could be lost | `SWITCH-020` |
| An `E` that is not clean, with a log entry `APPROVED` and `holds_window` above 0 on some account | all provisional figures are zero at `E`. Every barrier of a well-formed stream is clean, so such a stream alone never tests this | `SWITCH-015` |
| A request refused because the limit is used up, whose count was made in one life and read in a later one | the count could live in memory | `SWITCH-014` |
| A request approved in the same way as the last one within the limit | a program that refuses everything after a restart until the cycle closes passes | `SWITCH-021` |
| An account refused at the limit, and approved again after its cycle close | the reset could be missing | `SWITCH-022` |
| A `LIMIT_SET` in the middle of a cycle in which the account has already made requests, and a later request that would be refused if they counted | history could be counted unnoticed | `SWITCH-023` |
| An account without a limit that makes more requests in a cycle than some limit allows | the limit could apply to all | `SWITCH-024` |

A comparison that lacks a floor, a kind of kill or a run is *incomplete*, and one in which something is unequal that must be equal, or the reverse, has *failed*. Neither is passed (`SWITCH-036`). The floors may be spread over several streams, except what `SWITCH-048` asks of a long one. The stream `Z` of example Y16 has them all.

A kill is what its evidence shows, not what a record calls it. The life writes down its phase and the position it has reached before the signal, the program that started it sees the signal, and the restore that follows says where the run was put back to. A kill that counts made the run read a record again or ended a restore (*cut short*, `SWITCH-046`). An orderly stop at a barrier does neither.

A kill directly after a barrier at which a cycle has just closed shows nothing about the count, which is 0 there. Kills are aimed at barriers with `cycle_requests > 0`.

### 10.3 The refusal

This section is about a stream whose manifest is an ordinary one. Under a successor manifest no version but its own is applied (`year-change-design.md`, `SWITCH-082`).

A program that offers changed runs applies to a stream the version its manifest names, or version 4 to a version 5 stream up to a barrier. It refuses in these cases, before it changes a file:

- it is asked for any other version, version 3 on a version 5 stream included (`SWITCH-037`);
- it is asked for version 4 on a version 5 stream and one of the following holds, of which the first and the third can be switched off for a comparison (`SWITCH-043`):
  - it is given no barrier at which to stop (`SWITCH-009`);
  - the barrier named is not an accepted CHECKPOINT of the stream (`SWITCH-010`);
  - a record with status byte `0x01` and `category_code` 6 stands before that barrier (`SWITCH-011`);
  - the run has already committed a later table (`SWITCH-038`).

When the run stands at that barrier already, there is nothing to do and the program ends in order (`SWITCH-053`). A life that is given no version applies the manifest's (`SWITCH-039`). The test for kind 6 looks at two fields alone, so it also refuses the harmless case of a `LIMIT_SET` that fails a check, a damaged record included. In exchange it needs no judgement of the record. The refusal is what keeps one outcome for one `RUN_TAG`: with it, the choice of `E` is a way to run a stream, like the size of a batch, and no part of its result.

### 10.4 Well-formed streams

A version 5 stream is well formed when it has the properties of `rules-design.md` §9 and each account has at most one `LIMIT_SET`, after its opening, with a value in `1 ..= 65,535`. In such a stream no request is repeated or overtaken, so code 5 means that the limit was used up.

Two things a comparison needs are in no well-formed stream: a barrier inside a window (`SWITCH-015`) and an overtaken payment (`SWITCH-052`). A year with limits set early also lacks a stretch of offered barriers long enough for a late fee that depends on an earlier one (`SWITCH-020`). Whoever builds the comparison makes a second, short stream by hand for them, as example Y16 does. The generator of the year need not know it.

### 10.5 What a comparison cannot see

A comparison compares bytes and reads records. The first kind of doubt can be met by what a line makes it check, the second cannot.

**Excluded by a line:**

| A comparison in which | does not pass, by |
|---|---|
| nobody compared with the oracle, or the throughout run was itself restarted | `SWITCH-044`, `SWITCH-013` |
| another executable of the same name, without version 4, made the changed runs | `SWITCH-029`, by the hash of the file |
| N1, N4 or N5 had an argument the changed runs lacked, other than the names of the run's directory and files | `SWITCH-029` |
| a life that stopped in order is called killed, or a kill fell elsewhere than the record says | `SWITCH-046`, by the restore after it |
| bytes and records were put together without starting a program | `SWITCH-047`: such runs were not made |
| a year stream has no history where it is changed | `SWITCH-048` |

**Outside what a comparison shows.** Two forgeries pass it:

- **Forged evidence.** Whoever writes the records, the evidence of the kills, the files and the hashes by hand, and says that the comparison started the lives, can write a report that meets every line. No line about the content of evidence excludes this. The digests in the report (`SWITCH-042`) let a second party repeat the runs. Bytes the program does not produce then show; a true result that was never run does not, until it is repeated.
- **A program made to deceive.** An executable can apply version 5 where the bytes cannot tell, version 4 in N4, and record 4 in both. It breaks `SWITCH-018`, which asks for the version of the rules applied, and no observation shows it. Only reading the source of the executable does.

Both have one root: **the version that ran is attested by the life's own record.** No byte of the table at `E` and none of the outputs bears witness to it. A year with two manifests closes the second in a stream that holds a witness, and in no generated one (`year-change-design.md` §8.2).

A pass thus means: if the records are what the lives left and the program does not lie about its version, the claim holds for the streams, the barriers and the kills of the report. The report says so, and that no change was tried after the first record of kind 6 (`SWITCH-049`).

## 11. House Rules

No published source the card year has opened prescribes a limit on the number of requests. The whole rule is the card year's own. The cycle it counts over is that of 12 CFR 1026.2(a)(4), as `rules-design.md` §6.4 uses it. Whether an issuer would owe its cardholder a notice of such a limit has not been examined.

| Id | Rule | Value |
|---|---|---|
| HR-M1 | Request limit | optional, for each account; 1 to 65,535 requests in a statement cycle |
| HR-M2 | How a limit begins | by a record, on any day, from the next record on; set once; earlier requests are not counted |
| HR-M3 | What counts | each request whose number is above all tested before it, whatever its response |
| HR-M4 | A request overtaken by a later number, on a limited account | refused |
| HR-M5 | Response to a request refused by the limit | code 5 `DECLINED_LIMIT`; tested after the route and the open account, before the amount |
| HR-M6 | When the count starts again | at the cycle close |
| HR-M7 | Codes and versions | rules version 5; record kind 6 |
| HR-M8 | Where the rules version of a year may change | the outcome is defined at every early barrier; a program offers the change at the offered ones |
| HR-M9 | When a comparison of changed runs has passed | when the comparison itself started every run, one executable made them all and shows in N4 that it can apply version 4, the oracle agrees, every run that must be equal is, every run that must differ does so in a decision, and every floor and every kill is there by its evidence |

## 12. Decisions & Alternatives

What was decided about the area as a whole is in `../decisions/mid-year-rule.md`.

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Files** | A design, a specs and an examples file of the area | Sections of `rules-design.md` and the next free numbers of its facets | The area reads as one piece, and the base stays the text of what every version shares. |
| **Lines that version 5 changes** | Bounded in the base to `R <= 4`, with a line here for 5 and higher | A table of replaced lines in this area's specs | A reader of one line sees for which versions it holds. |
| **A request decided before the limit and repeated after it** | Counts | The record that sets the limit names the first request number to count; the test reads `window_next` | It costs up to the whole limit of one cycle, only in streams that repeat legs from before the limit in ascending order; no well-formed stream does. A number in the record could be wrong in ways that need rules of their own. `window_next` belongs to the decision, and the added rule would then depend on state it does not own. |
| **Request beyond the decision log** | Counts, response `UNLOGGED` | Not counted | The limit test cannot see `window_base`. The account did make the request. |
| **Limit test on an account that is not open** | Made and counted | Skipped while `status = 0` | The test reads only claimed bytes. The response is `DECLINED_NOT_OPEN` either way. |
| **Requests refused by the limit** | Not in `cycle_requests` | Counted beyond the limit | The count cannot exceed the limit, which gives VL2, and cannot overflow. The refusals can be counted from the approvals. |
| **Early barrier** | Decided by the first *accepted* `LIMIT_SET` | By the first record of kind 6 | The claim is stated as widely as it is true. A program offers fewer barriers (§10.3), because that is cheaper to test. |
| **What shows that version 4 ran** | A record made by each life, and a dead letter by the same executable in N4 | The record alone; a field in the table that names the version | A record can be wrong without a trace. A field in the table would make the tables of the two runs differ, and something would have to be masked. |
| **A case the stream does not contain** | The comparison is incomplete, a result of its own | Passed with a note; failed | "Passed" would claim what was not tested. "Failed" would hide that nothing was found wrong. |
| **Where the floors must stand** | Anywhere in the comparison, three of them also in a long stream | All in each stream | A year cannot have a barrier inside a window and stay well formed. |
| **A run that goes back to version 4 after a limit** | Outside the rules | A defined outcome | A definition would oblige version 4 to say what it does with bytes it holds to be zero. |
| **How a kill is shown** | The life's own evidence before the signal, and the position the next restore gives | The word in the record; the bytes cut from the outputs | A word shows nothing. A kill may leave no output to cut, and a test may append a tail of its own. |
| **Runs brought from elsewhere** | Count as not made | Accepted with their records | A comparison that did not start a life knows of it only what someone wrote. |
| **Version in the savepoint header** | None | A field that names the version that committed the table | It would observe what is now attested, but the header is the engine's and knows no rules. An executable that lies in a record could lie there too. |
| **What a comparison masks** | Nothing | The claimed bytes; the run tag | An early barrier makes every byte comparable. A mask would hide the bytes the area is about. |

## 13. Requirement Lines

The lines are in `mid-year-rule-specs.md`; the numbers stand for `NC-GYM-CARD-RULES-LIMIT-…` and, in the second table, `NC-GYM-CARD-RULES-SWITCH-…`.

| Section | Lines of `LIMIT` |
|---|---|
| §1, run parameters and runs that do not differ | 001 accepted parameters, 002 a run without an accepted `LIMIT_SET`, 003 a limit that never declines |
| §3, the record | 004 kind, 005 payload, 006 unknown kinds, 007 to 009 what is dead-lettered, 010 what is accepted, 011 known bytes |
| §3, the slot | 012 AUTH, 013 response codes, 014 bytes a record leaves alone, 015 slots the limit does not write |
| §4 | 016 and 017 the first `LIMIT_SET`, 018 a later one, 019 no output |
| §5.1, §5.2 | 020 when the test is made, 021 to 024 its four rows, 025 what it does not read |
| §5.3 | 028 code 5, 029 route and open account first, 030 funds, 031 approved, 032 the log entry, 033 no hold in the window, 034 no output |
| §5.4 | 026 a count stands, 027 a leg from before the limit |
| §5.1, what the cases of the base may write | 035 no decision, 036 beyond the log, 037 every kind of record |
| §6 | 038 code 5 at settlement, 039 to 041 the cycle close, 042 what a step may write |
| §7, the invariants | 043 VL1, 044 VL2, 045 VL3, 046 VL4, 047 VL5 |
| §7, the checker | 048 one table, 049 below version 5, 050 a run whose version changes, 051 the slot reported |

| Section | Lines of `SWITCH` |
|---|---|
| §9.1, R4 | 001 equal tables, 002 claimed bytes at `E`, 003 every barrier, 004 outputs, 005 a barrier that is not clean, 006 several changes, 007 stop and resume, 008 no conversion |
| §10.1, the runs | 012, 013, 017, 025, 027, 028, 030 to 035, 040, 044 |
| §10.1, who ran version 4 | 018, 028, 029, 041, 043 |
| §10.1, the year | 048, 050 |
| §10.2, the floors | 014, 015, 016, 019, 020 to 024, 051, 052 |
| §10.2, results and kills | 026, 036, 045, 046 |
| §10.3, the refusal | 009, 010, 011, 037, 038, 039, 043, 053 |
| §10.5, evidence and report | 042, 047, 049 |

## 14. Open Questions

1. Whether a limit may be raised, lowered or removed. That needs a number on the record, to tell a repetition from a second change.
2. Whether a count could begin with what the approvals already show. That would test whether the state of a new rule can be derived from the entities, at the price of a settlement step that sees the limit was set.
3. Whether a year that has gone back to version 4 by mistake can be recognised from the table: `request_limit` is not 0, and requests at or above `limit_next` are decided. VL5 finds it from the ingress. The table alone shows `window_next` above `limit_next`, but so does a year in which requests preceded the limit and none followed.
