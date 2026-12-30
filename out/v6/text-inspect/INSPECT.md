# Inspection of the text of rules version 6 (stand-in)

Branch `cc/v6-text`, commits `c73a4fde..11759274`, inspected on 30 December 2026. Documents and Python only; the branch holds no Rust.

**This part is about `11759274`. The verdict on the corrected text, `792f11d5`, is MERGE: see "Second look" at the end.**

## Verdict: DO NOT MERGE

Two contradictions stop a code lane. Both are in old lines that nobody changed, and both can be closed by editing about ten sentences. The rules themselves held up. My own model, written from the text alone, agrees with every example, every vector and both of the author's models, and no rule has to change.

After the two fixes the text can be merged without another full inspection. A check of the changed lines is enough.

Paths below are under `docs/intent/gym/card-year/` unless they begin with `gym/`. "At version 6" means a run with `R = 6`.

## Blocking findings

### 1. By three requirement lines the generator must write clearings that the rules reject

**What is wrong.** Version 6 puts the issuer's answer time into bytes 16 to 19 of a request's payload. `STANDIN-016` and `STANDIN-017` reject a clearing that has anything but zero there. Three older lines, all marked `[x]` and none naming a version, still say that a clearing has the request's whole payload:

- `WORLD-059`: the generator gives a clearing "the 64 payload bytes of the authorization request it clears". World design §4.4, item 3, says the same.
- `WORLD-127` and property W14 (world design §7): the checker reports a clearing that "differs from the leg in amount or payload".
- `WORLD-171` and mutation kind 20 (world design §8.3): the inserted clearing carries the request's payload.

**How known.** I ran the set `standin` through my model.

- `WORLD-075`, which asks for zero wherever the rules list zero, contradicts `WORLD-059` at version 6.
- With clearings written as `WORLD-059` says, all 802 clearings are dead-lettered with reason 11. `WORLD-053` then makes `generate` fail with exit code 70.
- With clearings written as the rules say, all 802 differ from their request, so `WORLD-127` makes `check` report every one. That breaks `WORLD-106`.
- The Rust checker compares whole payloads today (`gym/card-year/src/world/check.rs:406`).
- The author's Python generator writes zeros, so none of the author's checks could show this.

**Smallest change.** Say "payload bytes 0 to 15 of the request, and zero after them" in the three lines and the three design places.

### 2. The invariant checker must report a fault on a stream that is right

**What is wrong.** `PROOF-186`, `[x]`, says that on a well-formed stream the checker reports a violation "when an approval has a flag set". At version 6 a well-formed stream does set a flag: a clearing that comes before its advice is posted with `NO_APPROVAL`. `WORLD-493` requires such approvals in the set `standin`, and `PROOF-1335` runs the checker over that set. `STANDIN-085` has the right rule, but the proof leaf has no line for it.

Five design sentences say the same as `PROOF-186` without naming a version: rules design §7 (last sentence), approval-life design §6 (last sentence), world design §2.6 and §12, and the row "no approval flag" in proof design §8.

**How known.** In the set `standin`, 74 of 76 barriers have a flagged approval, 86 of them at the end. My invariants, with the rule of `STANDIN-085`, find no fault there.

**Smallest change.** End the flag part of `PROOF-186` at version 5. Add one `[ ]` line for version 6: on a well-formed stream only an approval with `response` 6 may have a flag, and only `NO_APPROVAL`. Bound the five sentences.

## Findings that do not block

They should be fixed before the lane that meets them starts. The first eight would mislead a builder or a test.

| # | Place | What is wrong | Smallest change |
|---|---|---|---|
| 3 | `PROOF-397`, `[x]` | It says that `measure` reports the stand-in latency P6 "where the rules define stand-in". They do now. No line says over which stream, and `measure` runs only `slice` and `year`, which have no late request. The program prints "the rules define no stand-in" (`gym/card-year/src/proof/measure/section.rs:299`) | Mark it `[D]`, or name the stream and mark it `[ ]` |
| 4 | `ENGINE-OPS-023`, `[x]`; engine design §3.3 | "Late" has two meanings. The specs file now defines it as an answer after the timer, and this line says that a late request returns `DROP`. `ENGINE-OPS-091` says that an approved late request returns `EMIT`. The design's new sentence "a late, repeated or unloggable number is dropped first" has the same clash | "A number below `window_base`" in the place of "late" |
| 5 | `ENGINE-TICK-045` | It promises the result of version 5 "when the table holds no approval with `response` 6". That is false when the decision log holds a 6, because the same step turns it into a response | Add "and no 6 in a decision log" |
| 6 | `ENGINE-SETTLE-091` | An approval without its advice "shall not count as due". If its clearing has arrived, the post rule applies and it is due. As worded, the debug check stays silent when the handler misses such a clearing | Add "and no clearing that is still to be posted" |
| 7 | `WORLD-491` | It asks for a declined request "whose account's counters exceed that limit alone". `STANDIN-074` forbids counters above a limit, so for the sum and the number no such request can exist | "that would pass that limit alone if it were counted" |
| 8 | `PROOF-1323` with `PROOF-427` | A new output line `advices` is required, and all output must have the form of proof design §4. The form printed there has no such line | Add it to the block, between `responses` and `states` |
| 9 | `PROOF-1330` | The test must continue the oracle from a table. The interface in proof design §9.1 has no way to start from a table | Name a test-only entry |
| 10 | `PROOF-1329` | The manifest of `standin-noon` is of kind `edited`, and that kind has two ways to count. With the base's counts it promises 76 checkpoints for a stream with 151, and `PROOF-051` and `-067` make `run` exit 1 | Add "with the counts of the file" |
| 11 | World specs, preamble | One sentence says that a line without a version holds for "1, 2, 3, 4 and 5", another that it covers every version. The definitions of late fee amounts, hold settings and limit settings also stop at 5 | Extend them to 6 |
| 12 | World design §2.8 and §4.8 | All eight rows of the floor table cite a line one too low (`-488` to `-495` for `-489` to `-496`), and §4.8 cites `-496` where `-488` is meant | Correct the numbers |
| 13 | `PROOF-206` | It promises a model for any accepted value of a list that lacks the four new parameters | Add them |
| 14 | Proof design §8 with `PROOF-201`, `-1352`, `-1366` | The design says that each invariant is shown able to fail. No line does this for VS3 and VS4 | Two rows in the table of planted images |
| 15 | Proof design §9.8, first row of the kill table | "Decline the repeat of request 1". By `STANDIN-051` a repeat is dropped and nobody answers it | "Drop the repeat" |
| 16 | Proof design §3 and §13.2 | §3 says that the claim on the counters does not rest on `standin-noon`; §13.2 says that it does | Drop it from §13.2 |
| 17 | `WORLD-091`; proof design §2, bullet `WORLD`; proof design §8, first sentence | Lists of versions or invariants that stop before version 6 | Extend them |
| 18 | Paragraph before `ENGINE-SETTLE-070`; engine design §5.4, step 4; §5.1, *Views* | "Noted" leaves out the advice. The number of operators and the reserved bytes of AUTH are given up to version 5 only | Add version 6 |
| 19 | Card-year design, retrieval dates | "The summary of the Mastercard rules" stands beside the statement that two of its rules were read as text | One sentence on which part was read how |

## The examples and checks

- **`standin_check.py examples` does not notice a missing row.** I deleted a whole row of state from S20, and the command passed. It prints the number of values but compares it with nothing.
- **Numbers in requirement lines are guarded by no script.** See my planted errors below.
- **Seven wrong programs that I planted break no example**, though the vectors find each of them: a reset that also clears the count of the request limit, one that stops at account 0, one that leaves out the last account, a hold of the clearing's amount, an advice that writes a clearing amount, code 5 for a declined late request when the request limit is used up, and a clearing without an advice that a step at midnight does not post. A builder who tests with the examples alone would miss them, so the oracle lane needs `vectors.json` as well.

## What I ran

### My model

| What | Result |
|---|---|
| Examples S01 to S65 | 1,778 comparisons, 0 differences |
| The author's `vectors.json` | 100 of 100 vectors, 18,264 records, 0 differences, no invariant violated |
| Own streams, 1,500, against the author's two models after every TICK and CHECKPOINT and at the end | 364,343 records, 58,985 checkpoints, 0 differences |
| The same with a restart at every checkpoint from the table alone, in all three models | 0 differences |
| VS1 to VS3, VS5, VS6 and the changed older invariants on these streams | 0 violations |
| The same streams without advices and answer times, versions 5 and 6 | equal but for `network_next`, as the text says |
| The set `standin` | 4,349 records, 76 checkpoints, 0 violations with VS4 included, no checkpoint with a counter above 0 |
| Older documents at this commit | version 1 to 3: 2,956 of 2,956 values. Version 4: all but one row, noted in the version 5 inspection. Version 5: 1,561 values, 0 differences; my old script cannot read K33 |

The hard places occurred often enough to mean something: 4,906 approvals and 5,966 declines by the network; 2,620 advices before their request; 2,211 repeated ones; 1,382 for a request the issuer had answered; 422 approvals never advised to the end; 311 waiting for longer than a hold lives; 167 approvals on an account that is not open; 2,555 accounts with a request limit; 7,085 control records with a counter above 0.

### Requirement lines

By my own script:

- 3,102 lines before and 3,361 after. All ids are unique and none is lost.
- 259 lines are new, all `[ ]`, each with one "shall".
- 121 lines changed and no marker did. The author's printed list turns each old line into the new one exactly.

I read all 121 pairs. Each bound is right and nothing true was lost. The widened `[x]` lines claim nothing untested, because the header of each file says that a version the program does not follow yet is not counted.

### Collisions with other branches

- `cc/v5` changes the marker of 14 of the 121 lines, `cc/v5-world` of 16 and `cc/v3` of 5. Trial merges in my clone conflict in `engine-specs.md`, `mid-year-rule-specs.md`, `world-specs.md` and `proof-specs.md`. The right result is this branch's text with the other branch's marker.
- **`cc/v7-text` uses 98 of the ids that this branch uses, for other lines** (for example `ENGINE-OPS-079` and `WORLD-535`), and it changes 12 of the same 121 lines. One of the two must be renumbered before both are merged.

### The author's commands

I ran the page's commands on a copy of the branch at `11759274`. Every one ended with exit code 0, and every number equals the page's.

| Command | Result |
|---|---|
| `standin_check.py examples` | 66 of 66 examples in both models, 1,792 values |
| `standin_check.py raised` | 677 numbers raised by one, all noticed |
| `standin_check.py misreadings 200` | 48 of 48 shown by a stream and by an example |
| `standin_check.py compare 1000` | 259,965 records, 32,712 checkpoints, 65,424 restarts, 0 differences, 0 violations |
| `standin_check.py planted` | 7 of 7 images reported as wanted |
| `standin_check.py vectors` | 100 vectors, 0 differences |
| `standin_world.py` | 4,349 records and 199 advices in `standin` |
| `standin_docs.py lines`, `facts`, `planted` | 2,772 lines, 259 of them new; 142 numbers right; 142 changed one at a time, all noticed |
| The scripts of versions 4 and 5 | 34 of 34 examples (1,342 values); 49 of 49 (2,258 values) |

### Errors I planted

37, one at a time, in copies of the author's tree: 17 in the models, 4 in the examples, 16 in design and requirement text.

- All 17 in the models were noticed.
- Of the 4 in the examples, 2 were noticed (an amount, an outcome) and 2 were not (a deleted row, a false sentence).
- Of the 16 in the text, 1 was noticed, a wrong citation. The 15 others passed. Among them: "at or above" for "above" the greatest amount, `standin_count` at byte 37, the timer's range in `STANDIN-001`, a wrong response code in a requirement line, the size and the account number of the set `standin`, a default in the sample manifest, and the order of the draws in `WORLD-478`.

The author's page says that 142 numbers are checked, and that is true. It should not be read as "the numbers of the text are checked".

### Rust

The tests did not run at `11759274`. My turn at the machine lock came only after the fix round, so I moved my clone to `792f11d5` first and ran them once there. The two commits between differ in documents and Python alone. The result stands under "Second look".

Two test files read a design document while they run: `tests/proof-errors.rs:164` (proof design) and `tests/proof-core/versions.rs:606` (world specs). The author's page names only the first.

The page lists eight places in Rust tests that take 6 for an unknown version. All eight are right, and at this commit there are also `tests/world-params/pay.rs:173` and `oracle/tests/approval_life.rs:1522`. The version 5 branches have many more, which a version 6 lane will meet. In `tests/`: `proof-core/versions.rs`, `proof-core/pipeline.rs`, `run-assemble.rs:101`, `run-start.rs`, `wire.rs`, `world-check/holds.rs`, `limits.rs` and `payments.rs`, `world-params.rs:1608`, and `world-params/fees.rs`, `holds.rs` and `limits.rs`. In `src/`: `run/inputs/tests.rs`, `world/mutate/tests.rs` and `world/mutate/tests/payments.rs`.

## Where the text was silent or double when I built the model

The rules left nothing open that changes a result. Three places made me choose, and the choice made no difference:

- §5.1 says that `network_next` changes "in every case", §5.3 that a repeat changes nothing. Both are true, because a repeat's number is always lower.
- The place of the reset within a settlement step is free, and the text says so.
- Whether the request limit is tested before or after the network answers is not stated. The two share no byte.

## How independent the author's two models are

Of about 100 and 80 lines of code they share 4, and those are trivial. Model A decides line by line. Model B translates a version 6 record into version 5 and keeps the network's state as one number. So "written in two different ways" is true of what is new. Both come from one author, and each stands on the version 5 model of the same letter, so a shared misreading of the text was possible. My model is the third reading, and it found none.

## The author's claims

- Claims 1 to 5 (order of tests, request limit, repeats, never advised, versions 5 and 6) hold in my model and streams.
- **Claim 6, nine wrong programs pass every invariant.** The nine are marked in proof design §11.2, each with an example that breaks. I also found that every one of the 48 misreadings is caught by at least two vectors.
- Claim 7 (`standin-noon` is weak) is said plainly in §3 and contradicted in §13.2 (finding 16).
- Claims 8 and 9 (no write to APPROVAL by the network's operator, no change of chain) agree with the text. They are claims about a program that does not exist yet.

## The conditions of ruling 2.3

| Condition | Met? |
|---|---|
| World lines for answer times, silences and advice edits before a generator | Yes, `WORLD-465` to `-535`. Finding 1 stops the generator all the same |
| "Both answered" named as excluded and never attacked | Yes, in rules design §10, the decision document and proof §13.2 |
| The manifest lines covered by a model | Yes, thirteen lines |
| What no check can see is said plainly | Yes, §10 opens with the reset at midnight |
| A rule for a late request on an account with a request limit | Yes, §5.2 and S53 to S57 |
| "6 or higher" where a line holds later | Yes in the rules, engine and proof leaves. The world leaf says "is 6", as its older lines do for their versions |

Also checked:

- APPROVAL bytes 32 to 39 and byte 51 are written by nothing. Bytes 32 to 35 are promised to nobody, and byte 51 stays held for reversals, as before.
- I found no text of a later area and no card network named in a specs file. The decision document reads without knowledge of its history.

## The card-network manual

I read rules 2.2.2 and 2.3, global and United States, and the definition, in the text copy of 9 June 2026.

| Statement in the design | Result |
|---|---|
| A response not received in time sends the transaction to stand-in or to another provider the issuer names | Confirmed, rule 2.3 |
| Issuers must use the service for credit programmes and answer for what it authorizes | Confirmed, rule 2.2.2 |
| Limits at or above the network's defaults; daily accumulative limits that may be set higher | Confirmed |
| Three causes: issuer unavailable, not deliverable, too late | Confirmed, definition |
| Debit bounds in the United States: 4 transactions and 50 dollars on day 1, 6 and 200 dollars by day 4 | Confirmed |
| Card verification, authentication value and chip cryptogram are checked in stand-in | Confirmed |
| A timer value; a limit for a United States credit card | Silent, as the design says |
| How the issuer learns of an approval | Silent in these rules, as the design says. The manual does use advice messages elsewhere, for final amounts from an acquirer, so "says nothing of an advice" in the decision document should read "of an advice for stand-in" |

Grading these rules as "text" is honest. It departs from the working instruction to grade them as a summary, which was given before the text was at hand. No rule takes a value from the manual.

## The seven forks

1. **No change from version 5 to 6 inside a year.** Agree. The network would start with no memory of the request numbers it has seen. A rule for that can be added later without changing any stored year. A specialist would say that real networks switch such services on in the middle of a year, which is true and costs nothing here.
2. **A timer of 2 seconds.** Agree, since it is a setting. A specialist would call it short: the one published figure known here is 10 seconds. Nobody should quote it as realistic.
3. **Limits start again each day, also during a long outage.** Agree for now. This is the fork a specialist is most likely to object to, because printed limits tighten over up to four days. Here a four-day outage allows 2,000 dollars on one account, 500 a day. Only one spare byte is left beside the counters, so adding it later is a new version and not a setting. Julian should confirm it knowingly.
4. **Six settings for how issuers behave are written into the file's header.** Agree. They change no rule, and without them nobody could repeat a test with a worse outage.
5. **A small test world of its own, eleven weeks and 16 accounts.** Agree. In the larger world the limits almost never refuse anything. One weak point: only one request in it is refused by the daily sum alone, so a small change of the generator can empty that case.
6. **25 more runs in the check before each merge.** Agree, and it is the first thing to cut if the check is slow, because version 6 adds no new stage.
7. **Approvals without an advice are counted and not treated as a failure.** Agree. The program cannot tell a lost message from a late one. A specialist would expect somebody to chase old ones, so the count should be described as open items and not as harmless.

None of the seven contradicts a ruling, and none hides a further decision that I could find.

## Not verified

- No Rust of version 6 exists, so nothing here shows that a program does what the text says.
- `PROOF-1331` and `PROOF-1337`, the least numbers that two attacks must reach, were not computed. They need the Rust draws and real kills.
- The SHA-256 of the manual stated in the design is that of a PDF I do not have. My text copy has another hash, as expected. Hashing the PDF would settle it.
- The statements on the second network's rules (10 seconds, authorization code) come from a summary that I did not see.
- Of `proof-design.md` I read the changed text and the sections it touches. Another reader searched the rest for version words. I also read, in the engine, world and proof specs, the old lines without a version that speak of approvals, responses, clearings, flags, payloads or reserved bytes (about 175), and found nothing beyond the list above. An old sentence of the designs could still be wrong at version 6, as in findings 1 and 2. The files' own rule asks for a read of every such line before the program follows version 6.
- Findings 9, 10 and 13 to 18 were first noted by two readers I used for the long files. I confirmed each against the text.

---

# Second look, at 792f11d5

## Verdict: MERGE

Code lanes and later texts may be started from this text as it is. Both blocking findings are closed, all 17 others are closed, and no rule changed. I found two small leftovers, 20 and 21 below. Neither holds up a lane.

One thing stands outside the text: at my first look, `cc/v7-text` used 98 of the same ids for other lines. One of the two branches must be renumbered before both are merged. I did not check that branch again.

I read the whole difference `11759274..792f11d5` (17 files, two commits).

## The findings of the first look

| # | State | Remark |
|---|---|---|
| 1 | Closed | The three old lines now hold for versions 1 to 5. `WORLD-536`, `-537` and `-538` say what holds at 6. The three design places agree |
| 2 | Closed | `PROOF-186` judges flags for versions 1 to 5, `PROOF-1376` from 6 on. The five design sentences are bounded. A sixth in rules design, which I had missed, was reworded as well |
| 3 | Closed | `PROOF-397` is `[ ]` and names stream, version, partition and batch size |
| 4, 5, 6 | Closed | As proposed. The old sense of "late" is also gone from rules design §5.2 |
| 7 | Closed | In my model the set has such a request for each limit: 30 for the number, 8 for the amount, 1 for the sum |
| 8 | Closed | |
| 9 | Closed | `Model::from_table`, for tests only, with `PROOF-1377`. My own model restarts from the table alone at every checkpoint, so the line can be met |
| 10 to 13 | Closed | |
| 14 | Closed otherwise, and rightly | A second table over the last barrier of `standin`, because VS4 needs a well-formed stream. It also covers the flags of finding 2 |
| 15 to 19 | Closed | The sentence in the decision document as well |

The author also changed `WORLD-485`: the advice now has its slot in the payload too. That is right, because `STANDIN-022` rejects an advice whose two slots differ.

## Blocking finding 1 in my model

I wrote every clearing of `standin` from its request, with payload bytes 0 to 15 and zero after them.

- The result is byte for byte the author's stream. All 802 clearings belong to a request with an answer time above 0, so each one tests the change.
- No record is dead-lettered, and no invariant is violated at the 76 checkpoints.
- The new W14 rule accepts all 802. The old rule would report all 802.
- Mutation kind 20, on all 718 requests it may choose: no dead letters with 16 bytes, 718 with the whole payload.

**The old lines on older versions.** I ran the Python worlds of versions 1, 3, 4 and 5 (`slice`, `fees`, `expiry`, `limits`). No request or clearing there has anything but zero in payload bytes 16 to 63. The old and the new W14 rule accept every clearing (19,915, 2,010, 842 and 2,770). The Rust program accepts versions 1 to 4 only (`gym/card-year/src/wire/consts.rs:6`), so no test that cites `WORLD-059`, `-127` or `-171` can have run on version 6, and their `[x]` stays right.

## Blocking finding 2 in my model

At all 76 barriers of `standin`, neither the bounded `PROOF-186` nor `PROOF-1376` reports anything. At the end 86 approvals have a flag. All have `response` 6 and `NO_APPROVAL` alone.

The three new planted images give what the table says. With VS3's image my checker reports VS6 as well, because it always knows the egress. The table says so and judges that row without the egress file.

## What I ran at 792f11d5

| What | Result |
|---|---|
| Examples S01 to S72 but S66, my model | 1,992 comparisons, 0 differences. S67 to S72 are among them |
| `vectors.json`, my model | 100 of 100, 18,264 records, no invariant violated. The file is unchanged |
| 500 fresh streams (seeds from 700000) against the author's two models, with a restart at each of 18,915 checkpoints | 120,890 records, 0 differences, 0 violations |
| Requirement lines, my script | 3,366 lines, ids unique, none lost. 264 new since the base, 5 of them in this round, all `[ ]` |
| Changed lines | 129. The only changed marker is that of `PROOF-397`. The author's list turns each old line into the new one exactly |
| Author's `examples`, `raised` | 72 of 72 in both models, 2,006 values; 765 numbers raised, all noticed |
| Author's `lines`, `facts`, `planted` (images), `vectors`, `standin_world.py` | exit 0: 2,777 lines; 1,102 numbers and names at 412 places; 10 of 10 images; 100 vectors; `standin` with 4,349 records and an unchanged SHA-256 |

### Rust

One run at `792f11d5` under the machine lock, 15:19:01 to 15:25:37. The machine's last suspend had ended at 15:12:46, so nothing of mine spanned it and nothing had to be repeated.

| Tests | Passed | Failed | Ignored |
|---|---|---|---|
| Library (`--lib`) | 826 | 0 | 2 |
| `proof-core` | 234 | 0 | 0 |
| `proof-errors` | 74 | 0 | 2 |

The load average was far above 12 during the run. That could have caused a false failure, and there was none. The four ignored tests belong to longer scales. The tests cover the program of today, which does not know version 6. They show only that the new text broke no test that reads it.

### Errors I planted

At the first look 17 of my 20 planted errors in the text and the examples passed unnoticed. I planted the 20 again.

- 15 of those 17 are now noticed, and so are the 3 that were noticed before.
- **Two still pass:** a false sentence of prose in an example, and the 200 dollars by day 4 of the printed bounds. A script can hardly find either.
- I did not repeat the 17 errors in the models. All were noticed the first time, and the models are unchanged.

I also planted 8 errors in the lines of the fix round. **Six pass unnoticed:** bytes `0..20` for `0..16` in `WORLD-536`, version 6 added to `WORLD-059`, a wrong response and a wrong flag in `PROOF-1376`, `PROOF-186` without its bound, and partition `3` for `4` in `PROOF-397`. The author's page says that such lines are not covered. So the two repairs that mattered most are guarded by reading alone until a program follows them.

## New findings, neither blocking

| # | Place | What is wrong | Smallest change |
|---|---|---|---|
| 20 | Proof design §13.2, row R6 | It still says "The rules define no stand-in yet". The rules now define it, and §13.1 has a claim for version 6. The sentence is old, and I missed it at the first look | Move R6 to the claims, or say what of it is not claimed |
| 21 | `PROOF-1346` | It lists when VS3 to VS6 are named as skipped: no ingress, wrong kind, wrong barrier. The new planted image for VS3 relies on VS6 being skipped without the egress file, which is not in the list | Add "or its egress file" |

## Not verified in this round

- `standin_check.py misreadings` at this head: I stopped it unfinished after about 40 minutes on the crowded machine. So "56 of 56" is the author's number alone.
- `standin_check.py compare` and `standin_docs.py planted` at this head: not run. My 500 streams cover what `compare` does, but not its new check of `STANDIN-085` on 184 streams.
- `Model::from_table` and P6 exist only as text.
- The other points under "Not verified" above still stand, but for one. The SHA-256 that the design gives for the manual is that of the PDF now in Julian's `Documents` folder, so that point is settled.
