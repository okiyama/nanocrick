Provisional: built on the draft's recommended option. Julian has not ruled.

# mid-year rule — A Request Limit Added to a Running Year (`NC-GYM-CARD-RULES`, version 4)

Parent: `docs/intent/gym/card-year/rules/rules-design.md`
Decision draft: `../decisions/mid-year-rule.md`
Specs: `mid-year-rule-specs.md`
Examples: `mid-year-rule-examples.md`

## 1. Purpose

This document adds one rule to rules version 3 and says what must be shown about adding it. The rule is small: an account may have a limit on the number of authorization requests it can make in one statement cycle. What the area is for is the second part. A savepoint written under version 3, in the middle of the year, is continued under version 4, which keeps state that version 3 does not know. The outcome must not show where the change took place.

It is written at the level of the rules. It names no operator, no chain and no command, and it does not say how a program finds its state again. Everything of `rules-design.md` holds unless this document says otherwise, and its words are used in its sense.

**Version 4** is version 3 and the request limit. It has no new run parameter. "Version 4" as a mark means every run with `R >= 4`; what is marked "version 2" or "version 3" in `rules-design.md` holds at `R = 4` too. A run with `R <= 3` keeps every byte it has.

The numbers this area takes from supplies shared with other areas are the next free ones: rules version 4, record kind 6, response code 5. §9 lists who else may want them.

### 1.1 Terms

| Term | Meaning |
|---|---|
| Request limit | The greatest number of an account's requests that can be within the limit in one cycle; 0 means the account has none |
| Limited account | One whose `request_limit` is not 0 |
| Counting leg | An accepted `AUTH_DECIDE` of a limited account whose request number is at least `limit_next` |
| Within the limit, refused by the limit | The two results of the limit test (§4.2) |
| Claimed bytes | Bytes 40 to 45 of every AUTH slot |
| Early barrier | A barrier before which no `LIMIT_SET` stands that version 4 accepts. In a stream without one, every barrier is early |
| Offered barrier | A barrier before which no record stands whose status byte is `0x01` and whose kind is 6, whatever becomes of it. Every offered barrier is early; an early one is not offered when a `LIMIT_SET` that fails a check stands before it |
| Life | One process, from its start or resumption until it stops or is killed. It applies one version |
| Throughout run | A run with `R = 4` from the first record |
| Changed run | A run that applies the records up to and including one barrier `E` with `R = 3`, and the records after it with `R = 4` to the table committed at `E`. All other run parameters, `RUN_TAG` included, are the same in both parts, and the second part continues the outputs of the first and its last accepted epoch |

## 2. Record: `LIMIT_SET`

| `category_code` | Kind | Addressed to | `primary_value` |
|---|---|---|---|
| 6 | `LIMIT_SET` (version 4) | AUTH | the request limit, a number of requests |

Its 64 payload bytes are zero. It is the issuer's own event and corresponds to no published message.

A `LIMIT_SET` that passes the host checks is dead-lettered with reason 11 and `dlq_op_index = 0`, and changes nothing, unless all of these hold: `CRC_PRESENT` is set; the timestamp lies in the range of `rules-design.md` §3.4, test 2; `domain_id` is an AUTH slot; `1 <= primary_value <= 65,535`; `secondary_value = 0`; every payload byte is zero. No slot is consulted. A `LIMIT_SET` for an account that is not open, or that already has a limit, is accepted.

Below version 4, kind 6 is unknown and is dead-lettered with the same reason and index. So a malformed `LIMIT_SET` has the same outcome under every version, and only an accepted one tells version 4 from version 3.

## 3. Slot: AUTH

| Off | Type | Field | By | Meaning |
|---|---|---|---|---|
| 40 | u16 | `request_limit` | I | version 4: the request limit; 0 when there is none |
| 42 | u16 | `cycle_requests` | I, S | version 4: requests within the limit since the account's last cycle close, or since the limit was set when that is later |
| 44 | u16 | `limit_next` | I | version 4: one more than the highest request number tested against the limit; 0 before the first |
| 46 | 2 × u8 | reserved | — | |

Bytes 40 to 47 of APPROVAL and of LEDGER stay reserved. A data record that writes bytes 40 to 47 of any slot but an AUTH slot breaks the rules.

Request numbers end at 65,534, so `limit_next` is at most 65,535 and no field wraps.

## 4. Intake

### 4.1 `LIMIT_SET` on the AUTH slot of account `a`

| Slot | Written | Outcome |
|---|---|---|
| `request_limit = 0` | `request_limit = primary_value` | dropped |
| `request_limit` is not 0 (whatever the record's value) | nothing | dropped |

The limit holds from the next record on. Requests made before it are not counted, also those of the same window and the same cycle.

### 4.2 The limit test

It applies to every accepted `AUTH_DECIDE`, before the cases of `rules-design.md` §5.2, and whichever of those cases then applies. Let `n` be the request number. The first row that applies decides:

| Slot | Written | Result |
|---|---|---|
| `request_limit = 0` | nothing | within the limit |
| `n < limit_next`: repeated, or overtaken by a later number | nothing | refused by the limit |
| `cycle_requests < request_limit` | `cycle_requests += 1`, `limit_next = n + 1` | within the limit |
| otherwise | `limit_next = n + 1` | refused by the limit |

The test reads only the request number and the claimed bytes. It knows neither the amount, nor whether the account is open, nor the decision log.

### 4.3 The credit decision

The cases of `rules-design.md` §5.2 apply unchanged. Where they ask for a response code, one test more is made:

| Order | Test | Code if it fails |
|---|---|---|
| 1 | `issuer = 1 + (a mod I)` | 4 `DECLINED_NO_ROUTE` |
| 2 | `status = 1` | 3 `DECLINED_NOT_OPEN` |
| 3 | the request is within the limit | 5 `DECLINED_LIMIT` |
| 4 | `x <= open_to_buy − holds_window` | 2 `DECLINED_FUNDS` |
| — | all pass | 1 `APPROVED` |

Code 5 goes into the decision log like the other codes. The request is not emitted and adds nothing to `holds_window`.

### 4.4 What follows

- **A request counts whatever becomes of it.** One that is within the limit and then declined for its route, its account or its amount has used one of the account's requests. So has one beyond the sixteen entries of the decision log, whose response is `UNLOGGED`.
- **An overtaken request is refused.** Of the requests 1 and 0, in this order, 0 gets code 5 whatever is left of the limit. Reversing the order of legs therefore cannot evade the limit. Without a limit, 0 would be decided on its amount.
- **A leg repeated after it was tested has no second effect.** The test refuses it, and the case it then meets in §5.2 writes nothing: its log entry is taken, or its number is below `window_base`.
- **A request decided before the limit counts when its leg is repeated after it.** `limit_next` is 0 when the limit is set, and the claimed bytes cannot show what was decided before them. Each repeated leg whose number is not below `limit_next` uses up one request and has no other effect. Legs 1, 2 and 3, repeated in this order after a limit of 3 was set, use it up, and the account's next new request is refused (example L27). Repeated in descending order, only the first of them counts.
- **Numbers left out are not counted.** After request 3 alone, `cycle_requests` is 1 and `limit_next` 4.

## 5. Settlement

**Cycle close.** With the writes of `rules-design.md` §6.4, a cycle close of account `a` sets `AUTH.cycle_requests` to 0, whether or not the account has a limit. It leaves `request_limit` and `limit_next`. A step that closes two cycles does so twice. Nothing else in a settlement step changes a claimed byte: not the window close, not a closed day that is another account's cycle day, not a due test, not an ignored TICK.

- The reset stands in the step, so what decides the cycle of a request is its position. Requests of the window that ends at the midnight after the cycle day belong to the closing cycle, as postings do.
- An account that is not open closes no cycle and is never reset.
- After an account's last close of the range the count runs to the end of the range.

**Code 5 in the other rules.** The window close copies it to `APPROVAL.response`. The confirm rule treats it like any code but `APPROVED`: `state = DECLINED`, no hold. A clearing for such a request is posted in full with `NO_APPROVAL`, as for every declined request.

The limit, the count and the refusals stand on no statement.

## 6. Invariants

| Id | Invariant | Needs |
|---|---|---|
| V26 | An AUTH slot with `request_limit = 0` has `cycle_requests = 0` and `limit_next = 0` | one table |
| V27 | `cycle_requests <= request_limit`, `cycle_requests <= limit_next` and `limit_next <= window_next` | one table |
| V28 | Where `approval(a, n).response` is 5, and where log entry `n − window_base` of account `a` is 5: the account is limited, its `status` is 1, and `n < limit_next` | one table |
| V29 | From any barrier to any later one: a `request_limit` that is not 0 does not change; `limit_next` does not fall; and `cycle_requests` does not fall while the account's `cycles_closed` is the same | two tables |
| V30 | `request_limit`, `limit_next` and `cycle_requests` are what the account's records give (below) | one table and the ingress before the barrier |

All five hold at every barrier of every stream with `R >= 4`, V30 also in a changed run. A table that a life with `R = 3` committed is judged as one of version 3, also in a run whose stream says 4: a claimed byte that is not 0 at `E` would satisfy V26 to V28 and violates V13. Below version 4 they are neither evaluated nor named, and a byte other than 0 among the claimed bytes violates V13 alone. At `R >= 4` V13 covers bytes 6 to 7, 32 to 39 and 46 to 63 of AUTH.

**V30 in full.** Take the accepted `AUTH_DECIDE` records of account `a` that stand after its first accepted `LIMIT_SET` and before the barrier. `request_limit` is the value of that `LIMIT_SET`, or 0 when there is none. `limit_next` is one more than the greatest request number among them, or 0 when there are none. Call one of them *counting* when its number is greater than that of every one of them before it. `cycle_requests` is the lesser of `request_limit` and the number of counting ones after the last step that closed a cycle of the account, or of all counting ones when no step has. That step is the first effective TICK on the day `cut_day` of the account's last statement.

V26 to V29 do not show a count that is too low: a program that forgets the count satisfies V26 to V28, and V29 only sees a fall between two tables. V30 does show it, and so does the oracle.

## 7. The Claim

**R4.** *A savepoint committed at an early barrier by a program that applied version 3, in a run whose manifest names version 4, can be continued under version 4, which keeps state of its own in bytes no earlier rule uses, and without any conversion. The table at every barrier, the whole of egress and the whole of the dead letters are those of the throughout run, whichever early barrier was chosen, and also when either part is killed and resumed.*

### 7.1 Why the rules give it

1. **Before the first accepted `LIMIT_SET`, versions 3 and 4 have the same outcome.** Both dead-letter every other record of kind 6 alike. `request_limit` is 0 in every AUTH slot, so the limit test writes nothing and refuses nothing, and test 3 of §4.3 always passes. A cycle close writes 0 over 0. Hence the table at an early barrier is the same under both, and its claimed bytes are zero.
2. **What follows a barrier depends on the table committed there, the run parameters, the records after it and the last accepted epoch, and on nothing else.** The version is not in the table. The run tag is: a savepoint of a run whose manifest says 3 carries another tag and is refused (§11, question 3).
3. So the second part of a changed run starts from the table the throughout run has at `E`, and applies the same records under the same rules.

The first point has a price. No byte of a table or of an output shows which version a first part applied, so a "changed run" that never applied version 3 passes every comparison of bytes. The header of a savepoint does not show it either: it holds the epoch, the offsets, the hash and the time of the barrier (`NCSVPT.cpy`), and neither a rules version nor a program. That version 3 ran is therefore attested, not observed (§8.1, §8.5).

The equality is a fact about the rules. A run that lacks it shows a fault in a program or in the engine, never a peculiarity of the stream. It follows as well that the equality says nothing about whether the limit rule is right: two runs with the same wrong rule are equal. Only a comparison with an independent model shows that.

### 7.2 What the claim does not say

- **Not that nobody had foreseen the rule.** Version 4 is written down before the year begins, and one program may contain both versions. A first part written by a program that cannot know version 4 is a stronger claim, which this document does not make.
- **Not that a rule can be taken away.** After an accepted `LIMIT_SET`, going back to version 3 is outside the rules. The engine does not notice it: version 3 leaves the claimed bytes as they stand and enforces no limit (example W12).
- **Not that bytes can change their meaning,** or that the number or the kinds of slots can change.
- **Not that the old rules stay untouched.** The limit adds a test to the credit decision, a kind to the application checks and a reset to the cycle close. What needs no migration is the state.
- **Not that history can be made up.** A count starts at 0 when the limit is set.

### 7.3 What would falsify it

Any one of these, on any stream, with `E` early and nothing masked:

| Id | Observation | What is refuted |
|---|---|---|
| X1 | A byte of a table, at any barrier after `E`, differs between the changed and the throughout run | the state was not carried whole, or the second part read something that is not in the table |
| X2 | A byte of egress or of the dead letters differs | a decision depended on where the change took place |
| X3 | A claimed byte is not 0 in the image at `E` | the bytes were not free |
| X4 | The change is refused at an offered barrier, or needs a step that converts the image | "without any conversion" |
| X5 | Two early barriers give different results | the same as X1 and X2, without a throughout run |
| X6 | A kill in either part, followed by a resume under that part's version, changes a byte | state of the rule lives outside the table |

A refusal at an early barrier that is not offered is no observation against R4. The program declines to judge the record of kind 6 (§8.3), and the change at that barrier can still be made without the refusal (example W8).

A difference between the throughout run and the oracle does not refute R4. It refutes the limit rule as built, or the text of §2 to §5, and has to be settled first: until then R4 is shown for a rule nobody has checked.

## 8. The Comparison

### 8.1 Runs

| Id | Run | Compared with | Must be | Lines |
|---|---|---|---|---|
| T0 | The throughout run, one life from the first record to the last | the oracle: every barrier and both outputs | equal | `SWITCH-013`, `-044` |
| T1 | A changed run for each `E` tried | T0: every barrier, both outputs, the digest | equal | `SWITCH-012`, `-025`, `-028`, `-040` |
| T2 | T1 under a schedule of kills: before `E`; in the commit of `E`; while the second part restores; after the limit is set and before the next cycle close | T0 | equal | `SWITCH-014`, `-021`, `-026`, `-045`, `-046` |
| T3 | A run that changes to version 4 and back several times, each time at an offered barrier, and ends with version 4 | T0 | equal | `SWITCH-027` |
| N1 | The same stream with `R = 3` throughout | T0 | different | `SWITCH-030` |
| N2 | A changed run, killed at a barrier with a count above 0, whose `cycle_requests` is set to 0 in every image it resumes from | T0 | different | `SWITCH-031` |
| N3 | A changed run whose table is emptied at `E` | T0 | different | `SWITCH-032` |
| N4 | A run that changes at a barrier that is not early, with the refusals of §8.3 switched off | T0 | different | `SWITCH-033` |
| N5 | A run that goes back to version 3 after an accepted `LIMIT_SET`, with the refusals switched off | T0 | different | `SWITCH-034` |

T0 is one life because a loss at every restart would otherwise be in T0 as well: a program that keeps the count in memory, killed at the same barrier in all its runs, gives equal runs. Only the oracle finds that, so no comparison passes without it.

N1 to N5 show that the comparison can fail. All five are made over every stream. Their difference must be one in a decision: N1, N2, N4 and N5 approve a request that T0 refuses because the limit is used up, and N3 answers "not open" where T0 approves (`SWITCH-035`). Any stream with one accepted `LIMIT_SET` makes N1 and N4 differ by a dead letter, which shows nothing about the limit. An `N` run that does not differ in its place makes the comparison fail: the stream does not contain what the run is there to disturb. The examples W9 to W13 give the first difference for one stream.

**Who ran version 3.** Two things show it, and the bytes compared do not (§7.1).

- Each life leaves a record of the executable it was started from, the version it applied, the epoch and the table it began with, and the first record it read (`SWITCH-018`). A changed run counts as one only when these records say so (`SWITCH-028`, `-041`). A run that began again at record 0 would give the right digest too.
- A record can be wrong. The first part of N4 therefore has to dead-letter the first `LIMIT_SET` that version 4 accepts, and every life of the comparison has to be started from the same executable with the same arguments, apart from the version and from where it begins and ends (`SWITCH-029`). The executable is known by the SHA-256 of its file; two builds can bear one name.

N1, N4 and N5 are changes a program refuses (§8.3), so it has one argument that switches the refusals off and does nothing else (`SWITCH-043`). Every life of a comparison gets it, also those that would not be refused. The witness N4 then differs from a changed run in its barrier alone. The refusals themselves are tested apart from the comparison (example W14).

**Which `E`.** Over a stream of up to 92 days, every offered barrier. Over a longer one, at least the first, one in July and the last. A comparison without a year in it can pass, and then shows the claim for its own streams; the report says so, and claims the year only for a stream of at least 365 days changed in July (`SWITCH-050`). Its limits are therefore set from August on, or late in July. A long stream also has to have something to lose where it is changed: an open hold and a late fee of the running cycle at its `E` in July (`SWITCH-048`). A year without a request before the change would otherwise lend its length to the cases of a short stream. A barrier that is not clean needs a stream made for it (§8.4).

### 8.2 The stream must make it matter

At `E` the claimed bytes are zero in both runs. An equal digest therefore shows two things only: that the *old* state was carried, and that the new rule starts from zero. Whether the *new* state survives a restart is shown by T2 and by no run without a kill. Each half needs a stream in which later records depend on it.

| Floor, each at least 1 | Without it | Line |
|---|---|---|
| A hold open at `E` that is cleared after it | an image that lost its approvals passes | `SWITCH-016` |
| An account with `past_due = 1` and a late fee on its ledger at `E`, whose statement is cut after `E` | the current cycle could be lost | `SWITCH-019` |
| A late fee on a statement cut before `E` that changes the amount of a later fee | the statements could be lost | `SWITCH-020` |
| An `E` that is not clean, with a log entry `APPROVED` and `holds_window` above 0 on some account | all provisional figures are zero at `E`. Every barrier of a well-formed stream is clean, so such a stream alone never tests this | `SWITCH-015` |
| A request refused because the limit is used up, whose count was made in one life and read in a later one | the count could live in memory | `SWITCH-014` |
| A request approved in the same way as the last one within the limit | a program that refuses everything after a restart until the cycle closes passes | `SWITCH-021` |
| An account refused at the limit, and approved again after its cycle close | the reset could be missing | `SWITCH-022` |
| A `LIMIT_SET` in the middle of a cycle in which the account has already made requests, and a later request that would be refused if they counted | history could be counted unnoticed | `SWITCH-023` |
| An account without a limit that makes more requests in a cycle than some limit allows | the limit could apply to all | `SWITCH-024` |

A comparison that lacks a floor, a kind of kill or a run is *incomplete*, and one in which something is unequal that must be equal, or the reverse, has *failed*. Neither is passed (`SWITCH-036`). The floors may be spread over several streams. The stream `Z` of example W16 has them all.

A kill is what its evidence shows, not what a record calls it. The life writes down its phase and the position it has reached before the signal, the program that started it sees the signal, and the restore that follows says where the run was put back to. A kill that counts made the run read a record again or ended a restore (*cut short*, `SWITCH-046`). An orderly stop at a barrier does neither.

A kill directly after a barrier at which a cycle has just closed shows nothing about the count, which is 0 there. Kills are aimed at barriers with `cycle_requests > 0`.

### 8.3 The refusal

A program that offers changed runs applies to a stream the version its manifest names, or version 3 to a version 4 stream up to a barrier. It refuses in these cases, before it changes a file:

- it is asked for any other version;
- it is asked for version 3 and one of the following holds, of which the first and the third can be switched off for a comparison (`SWITCH-043`):
  - it is given no barrier at which to stop;
  - the barrier named is not an accepted CHECKPOINT of the stream;
  - a record with status byte `0x01` and `category_code` 6 stands before that barrier;
  - the run has already committed a later table.

A life that is given no version applies the manifest's. The test for kind 6 looks at two fields alone, so it also refuses the harmless case of a `LIMIT_SET` that fails a check, a damaged record included. In exchange it needs no judgement of the record. The refusal is what keeps one outcome for one `RUN_TAG`: with it, the choice of `E` is a way to run a stream, like the size of a batch, and no part of its result.

### 8.4 Well-formed streams

A version 4 stream is well formed when it has the properties of `rules-design.md` §9 and each account has at most one `LIMIT_SET`, after its opening, with a value in `1 ..= 65,535`. In such a stream no request is repeated or overtaken, so code 5 means that the limit was used up.

Two things a comparison needs are in no well-formed stream: a barrier inside a window (`SWITCH-015`), and, over a year with limits set early, a stretch of offered barriers long enough for a late fee that depends on an earlier one (`SWITCH-020`). Whoever builds the comparison makes a second, short stream by hand for them, as example W16 does. The generator of the year need not know it.

### 8.5 What a pass rests on

A comparison compares bytes and reads records. The first kind of doubt can be met by what a line makes it check, the second cannot.

**Excluded by a line:**

| A comparison in which | does not pass, by |
|---|---|
| nobody compared with the oracle, or the throughout run was itself restarted | `SWITCH-044`, `SWITCH-013` |
| another executable of the same name, without version 3, made the changed runs | `SWITCH-029`, by the hash of the file |
| N1, N4 or N5 had an argument the changed runs lacked | `SWITCH-029` |
| a life that stopped in order is called killed, or a kill fell elsewhere than the record says | `SWITCH-046`, by the restore after it |
| bytes and records were put together without starting a program | `SWITCH-047`: such runs were not made |
| a year stream has no history where it is changed | `SWITCH-048` |

**Outside what a comparison shows:**

- **Forged evidence.** Whoever writes the records, the evidence of the kills, the files and the hashes by hand, and says that the comparison started the lives, can write a report that meets every line. No line about the content of evidence excludes this. The digests in the report (`SWITCH-042`) let a second party repeat the runs. Bytes the program does not produce then show; a true result that was never run does not, until it is repeated.
- **A program made to deceive.** An executable can apply version 4 where the bytes cannot tell, version 3 in N4, and record 3 in both. It breaks `SWITCH-018`, which asks for the version of the rules applied, and no observation shows it. Only reading the source of the executable does.

A pass thus means: if the records are what the lives left and the program does not lie about its version, the claim holds for the streams, the barriers and the kills of the report. The report says so, and that no change was tried after the first record of kind 6 (`SWITCH-049`).

## 9. Meeting the Other Areas

Nothing here assumes how these areas are ruled.

| Area | Where the two meet | Left to whom |
|---|---|---|
| Interest | It may claim LEDGER `40..48`. The request limit writes only AUTH there, so there is no conflict over bytes. Interest may also want to be rules version 4 | the one that lands second takes the next version and contains the other |
| Stand-in | An answer the issuer did not give: whether the request counts, and whether the network knows the limit. **Both drafts claim response code 5:** the decision draft of the stand-in area gives it to `STANDIN_APPROVED`, an approval, and this document to `DECLINED_LIMIT`, a decline. One of the two must take another number before they are combined; that draft also uses 6 | whoever combines the two, for the code; stand-in for the rest. Here every accepted `AUTH_DECIDE` counts, whoever answers |
| Life of an approval | Whether a reversed or expired request gives its place back. A new record may want kind 6 | that area. Here a count never falls before the cycle closes |
| Disputes | none | — |
| Tokens and virtual card numbers | A limit for each token would need a count for each. AUTH `48..64` stays held for them | tokens |
| Base documents | `rules-design.md` §12 plans interest as version 4, §5.3 there holds the codes 5 to 14 as reserved, and §4.1 and §4.3 show bytes 40 to 47 of AUTH as slack. At `R = 4` this document stands in their place | whoever folds this document into that one |
| Another rule added to a running year | AUTH `46..48` and APPROVAL `40..48` are free | that rule |

When two areas want one number, the one that lands second takes the next free one. No rule here depends on a value of these numbers, only the encoded bytes do.

## 10. House Rules

No published source the card year has opened prescribes a limit on the number of requests. The whole rule is the card year's own. The cycle it counts over is that of 12 CFR 1026.2(a)(4), as `rules-design.md` §6.4 uses it. Whether an issuer would owe its cardholder a notice of such a limit has not been examined.

| Id | Rule | Value |
|---|---|---|
| HR-37 | Request limit | optional, for each account; 1 to 65,535 requests in a statement cycle |
| HR-38 | How a limit begins | by a record, on any day, from the next record on; set once; earlier requests are not counted |
| HR-39 | What counts | each request whose number is above all tested before it, whatever its response |
| HR-40 | A request overtaken by a later number, on a limited account | refused |
| HR-41 | Response to a request refused by the limit | code 5 `DECLINED_LIMIT`; tested after the route and the open account, before the amount |
| HR-42 | When the count starts again | at the cycle close |
| HR-43 | Codes and versions | rules version 4; record kind 6 |
| HR-44 | Where the rules version of a year may change | the outcome is defined at every early barrier; a program offers the change at the offered ones |
| HR-45 | When a comparison of changed runs has passed | when the comparison itself started every run, one executable made them all and is seen to apply version 3, the oracle agrees, every run that must be equal is, every run that must differ does so in a decision, and every floor and every kill is there by its evidence |

## 11. Provisional Answers

| Question of the draft (§6 there) | Option taken | What changes in this text if the other is taken |
|---|---|---|
| 1. A limit on the number of requests, or on money? | Requests | §3: limit and sum take four bytes each, with no room for `limit_next`, so a repeated leg counts twice or other bytes are needed. §4.2 adds amounts. §5 replaces the sum at each step by one derived from the approvals, which needs the cycle of each approval. V27 and V30 are rewritten. §7 and §8 stand |
| 2. Begin by a record for each account, or on one date for all? | A record | §2 falls away. A date and a limit become run parameters, and the first step after that date writes the limit into every AUTH slot; an account opened later needs it at its opening. "Early" then means before that step. §7 stands |
| 3. One manifest for the year, or a first part that knew nothing of the rule? | One manifest, one `RUN_TAG` | A changed run gets two manifests, the second naming the first's tag and `E`. The WORLD slot carries the old tag until the first TICK after `E`, so X1 needs an exception of eight bytes between those points. §7.2 loses its first item, and §8.3 becomes a test of the predecessor's tag |
| 4. May the added rule touch the old rules by a few lines? | Yes | §4.3 falls away: a refused `AUTH_DECIDE` ends before the credit decision, leaves no log entry and no `window_next`, and gets `UNLOGGED` when a later request passes it, or no response at all. Code 5 and V28 fall away. The reset of §5 would have to be made at intake, from a cycle the slot does not show |
| 5. Does the area keep its place after stand-in, the life of an approval and the rest of the account? | No, it stands on version 3 | The numbers of HR-41 and HR-43, and the version the first part runs under. The claim is then about the version before this one, whatever it contains |
| 6. May a leg repeated from before the limit use it up? (§4.4) | Yes, each such leg counts once | `LIMIT_SET` carries the first request number to count, or sets `limit_next` from `window_next`. L10, L26 and L27 change, and V30 starts at that number |
| 7. May a program refuse a change that would have been harmless? (§8.3) | Yes, after any record of kind 6 | `SWITCH-011` judges acceptance, "offered" and "early" become one word, and the program needs the application checks of version 4 before it starts |
| 8. How strict is "passed"? (§8.1, §8.2) | Every floor, every kind of kill and, for each stream, all five N runs | Fewer runs over a long stream: N1 to N5 only over one short stream. What the long stream then lacks is no longer noticed |
| 9. What must a long stream have of its own? (§8.1) | An open hold and a late fee of the running cycle at its change in July; without them the comparison does not pass | `SWITCH-048` limits the sentence about the year (`SWITCH-050`) and not the result, or asks for every floor in the long stream |
| 10. Do the refusals stay on in the runs of a comparison? (§8.1) | No, one argument switches them off in all of them | Only N1, N4 and N5 get the argument, `SWITCH-029` excepts it, and the changed runs are made as a user makes them; N4 then binds them less closely |

Questions 6 to 10 are not in the draft; they arise from this text.

## 12. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Where the version is written down** | Files of its own beside the rules leaf, with a list of the lines it changes | Edits in `rules-design.md` and `rules-specs.md` | It rests on answers not yet given. Removing three files undoes it. Given up: a reader at `R = 4` needs two spec files. |
| **A request decided before the limit and repeated after it** | Counts | The record that sets the limit names the first request number to count; the test reads `window_next` | It costs up to the whole limit of one cycle, only in streams that repeat legs from before the limit in ascending order; no well-formed stream does. A number in the record could be wrong in ways that need rules of their own. `window_next` belongs to the decision, and the added rule would then depend on state it does not own. |
| **Request beyond the decision log** | Counts, response `UNLOGGED` | Not counted | The limit test cannot see `window_base`. The account did make the request. |
| **Limit test on an account that is not open** | Made and counted | Skipped while `status = 0` | The test reads only claimed bytes. The response is `DECLINED_NOT_OPEN` either way. |
| **`cycle_requests` at a close of an account without a limit** | Set to 0 | Left alone | It is 0 already. One rule without a condition. |
| **Requests refused by the limit** | Not in `cycle_requests` | Counted beyond the limit | The count cannot exceed the limit, which gives V27, and cannot overflow. The refusals can be counted from the approvals. |
| **Early barrier** | Decided by the first *accepted* `LIMIT_SET` | By the first record of kind 6 | The claim is stated as widely as it is true. A program offers fewer barriers (§8.3), because that is cheaper to test. |
| **What shows that version 3 ran** | A record made by each life, and a dead letter by the same executable in N4 | The record alone; a field in the table that names the version | A record can be wrong without a trace. A field in the table would make the tables of the two runs differ, and something would have to be masked. |
| **A case the stream does not contain** | The comparison is incomplete, a result of its own | Passed with a note; failed | "Passed" would claim what was not tested. "Failed" would hide that nothing was found wrong. |
| **Where the floors must stand** | Anywhere in the comparison | All in each stream | A year cannot have a barrier inside a window and stay well formed. |
| **A run that goes back to version 3 after a limit** | Outside the rules | A defined outcome | A definition would oblige version 3 to say what it does with bytes it holds to be zero. |
| **How a kill is shown** | The life's own evidence before the signal, and the position the next restore gives | The word in the record; the bytes cut from the outputs | A word shows nothing. A kill may leave no output to cut, and a test may append a tail of its own. |
| **Runs brought from elsewhere** | Count as not made | Accepted with their records | A comparison that did not start a life knows of it only what someone wrote. |
| **Version in the savepoint header** | Not asked for | A field that names the version that committed the table | It would observe what is now attested, but the header is the engine's and knows no rules. An executable that lies in a record could lie there too. |
| **What a comparison masks** | Nothing | The claimed bytes; the run tag | An early barrier makes every byte comparable. A mask would hide the bytes the area is about. |

## 13. Open Questions

1. Whether the first part should be a run of a program that cannot know version 4 (§7.2), which question 3 of the draft puts after this slice.
2. Whether a limit may be raised, lowered or removed. That needs a number on the record, to tell a repetition from a second change.
3. Whether a count could begin with what the approvals already show. That would test whether the state of a new rule can be derived from the entities, at the price of a settlement step that sees the limit was set.
4. Whether a year that has gone back to version 3 by mistake can be recognised from the table: `request_limit` is not 0, and requests at or above `limit_next` are decided. V30 finds it from the ingress; the table alone shows it when `window_next` exceeds `limit_next`, but so does a year in which requests preceded the limit and none followed.
