# Inspection of the text of rules version 12 (tokens and virtual card numbers)

Branch `cc/v12-text`, commits `8834ce61..ace46660`, read in `/home/julian/Projects/nanocrick-v12-text`, 30 December 2026. "Design" is `rules/tokens-design.md`. Ids are given without `NC-GYM-CARD-`. All paths are under `docs/intent/gym/card-year/` unless they say otherwise.

## Verdict: DO NOT MERGE

Code lanes should not start from this text as it is. Three places in the requirement lines ask for two different things at version 12, and the test that has to replace a lost engine check cannot see the error it is there for. All four are closed by a few sentences in the engine, world and proof leaves. No payment rule has to change: my own model, written from the text alone, agrees with every worked example, every vector and both of the author's models.

## Blocking findings

**B1. `ENGINE-OPS-080` contradicts `ENGINE-OPS-129`.**
- *Place:* `engine/engine-specs.md` line 108, not changed by this branch, and line 562.
- *What is wrong:* `OPS-080` says "Where `R` is 6 or higher" that for a leg with the right issuer that is in time `card.network` shall set `op_scratch[1]` to 1. `OPS-129` says that at `R` 12 or higher it shall set 6 when the leg carries a token that is not good, "in time and late". For a bad token in time both hold, with different values. If a builder follows `OPS-080`, the issuer never learns that the token was refused and decides the request on its credit.
- *How I know:* by reading. The table of bounded lines before `OPS-123` does not list `OPS-080`. The author's `lines` check looks at lines that end at 11, not at old lines that say "or higher".
- *Smallest change:* bound `OPS-080` to "6 to 11" and add the row `OPS-080` to `OPS-129`.

**B2. `WORLD-509` contradicts `WORLD-640`.**
- *Place:* `world/world-specs.md` lines 421 and 732, and the table of exceptions at the head of the version 12 part.
- *What is wrong:* the header says that every line which says "is 6" and holds for 10 holds for 12 as well, except those in its table. `WORLD-509` is not in the table. It judges the order of a stream (property W15) with 1 to 7 as the known record kinds, so a `CREDENTIAL` is passed over. `WORLD-640` gives a `CREDENTIAL` a rank and judges its order. One stream with a `CREDENTIAL` out of place is good by the first line and bad by the second.
- *How I know:* by reading.
- *Smallest change:* add the row `WORLD-509` to `WORLD-640`.

**B3. Nobody says whether a `CREDENTIAL` in the wrong slot breaks property W11, and three lines disagree.**
- *Place:* `world/world-specs.md` `WORLD-123` [x], `-151` [x], `-511`, `-643`; `world/world-design.md` §8.3 (kinds 14 and 15) and §16.5; `rules/rules-design.md` §3.2.
- *What is wrong:* mutation kinds 14 `wrong_slot_kind` and 15 `slot_out_of_plan` choose "any message". `WORLD-643` says that this includes `CREDENTIAL` records at version 12. `WORLD-151`, marked `[x]`, says that `world::check` then reports W11. `WORLD-511`, which holds at 12 by the header rule, says that W11 passes over every kind outside 1 to 7. `WORLD-123` appeals to the slot that `rules-design.md` §3.2 names for the kind, and that table has no row for kind 12. §16.5 lists the readings of W1, W3, W9 and W15 and is silent on W11. The new W23 would report the stream, but `WORLD-151` asks for W11.
- *How I know:* by reading. The author's Python plays kinds 76 to 84 and not 14 or 15 on a `CREDENTIAL`.
- *Smallest change:* one line that at version 12 W11 also judges the `domain_id` of a `CREDENTIAL`, a row for `WORLD-511` in the table of exceptions, a sentence in §16.5, and a row for kind 12 (or a pointer to design §3.2) in the table of `rules-design.md` §3.2.

**B4. The test of `PROOF-1462` cannot see an operator that forgets which kind of slot it writes to.**
- *Place:* `proof/proof-specs.md` lines 1509 and 1510, `proof/proof-design.md` §18.3.
- *Why it matters:* from version 12 on, the engine no longer reports `card.network` when it writes bytes `48..56`, or `card.issuer` when it writes `56..64`, of a slot that is no account slot. `ENGINE-OPS-136` forbids it "also when the operator is called directly", and `PROOF-1462` is the only test of direct calls.
- *What is wrong:* the test fills the slot with 64 bytes that are not zero, and leaves the records open. Every path that writes a number's bytes first looks at the slot: is the word empty, is the card active, is the account open, is the log entry free. With no zero byte the log entry is never free, so an approval is never reached.
- *How I know:* I removed the check of the slot's kind from the issuer in my model and handed it records on slots without a zero byte (`model/mask_test.py`):

| Record handed to the faulty issuer | Uniform patterns that show the fault, of 255 | Random patterns, of 20,000 |
|---|---|---|
| A purchase by the virtual card that ought to be approved | 0 | 0 |
| Issue of a virtual card | 63 | about 25 % |
| End of a virtual card | 191 | about 75 % |

  Over a slot whose bytes look like an open account with an empty log and an active card, the purchase shows it too. `PROOF-1463` does not help: it holds its two faulty operators against `PROOF-1461`, not against `-1462`, and both write their byte always.
- *Calibration:* behind `card.edge` such a record is a dead letter, and `PROOF-1461` with the comparison against the oracle catches wrong writes that the streams reach. The gap is the promise about direct calls. It is the least urgent of the four, but a proof lane that builds the line as written would mark `OPS-136` as tested when it is not.
- *Smallest change:* in `PROOF-1462` name the records (issue and end for each of the three classes, and an authorization leg of each class that would be approved) and a second filling of the slot, one that reads as an open account with an empty log and an active word of a fitting kind. In `PROOF-1463` require that a `card.network` and a `card.issuer` without the check of the slot's kind fail `PROOF-1462`.

**The bytes that lose the engine's check**, in full:

| Slot | `card.network`, `48..56` | `card.issuer`, `56..64` |
|---|---|---|
| APPROVAL | state, response, flags, the reserved byte 51, hold | posted, `settled_s` |
| LEDGER | the cycle's payments | past due, the cycle's late fee, reserved |
| STATEMENT | payments | reserved |
| WORLD | reserved | reserved |

`engine-design.md` §12.1 names the state, response, flags, hold and posted amount of an approval and "what the cycle has gathered". It leaves out `settled_s`, byte 51, STATEMENT and WORLD. Today's issuer in `src/ops/issuer.rs` takes the account from the payload and writes to whatever slot it was handed, so the check has to be written; it does not exist by itself.

## Findings that do not block

1. Design §7: "The one exception is a stream that version 10 dead-letters for one of the two reasons just named" cannot happen under the premise of its own paragraph (no `CREDENTIAL`, no number). The paragraph should name the real exception: a run whose settings need a ninth digit is accepted at 10 and refused at 12.
2. VT4 in design §8 is wider than its line `TOKEN-069`, which leaves out the last good month. `TOKEN-067` (VT2) uses the month of `last_settle_ns` and does not say what it is before the first settlement step, when that field is 0.
3. `RULES-WIRE-020` and `INV-013` lost an "and" or a comma in their lists of kinds. So did several sentences of `world-design.md`; some of those come from the base.
4. `ENGINE-OPS-130`, `-134` and `RULES-TOKEN-045` say "the same leg with `secondary_value` 0". The keyed value covers that field, so the leg so changed would be refused. "With the same result of the presentation" is meant and should be said.
5. `engine-design.md` §3: after the inserted sentences it is unclear what the following sentence refers to.
6. The page (fork 1) says that nobody gains a purchase from a `CREDENTIAL` on an account that is not open. That holds in time only. When the issuer is late the network approves such a token with code 6 (T27, request 1), as it approves the card itself since version 6. The design text is right.
7. Design §12 does not mention that bit 7 of APPROVAL byte 1 is allotted to the later area as "made with a virtual card" (`ALLOCATION.md`). "An approval does not say which number it came under" becomes partly untrue then, and nothing says which leg decides when the two disagree (T35).
8. The author's document checks read no requirement line for its meaning (see "Errors that I planted").
9. Two rules stand in the lines and in no example or vector. (a) `TOKEN-057` and `TICK-047` end the numbers of every account, open or not. A settlement step that skips accounts which are not open breaks nothing that is stated, and it is an easy mistake. (b) The request of an ended token counts toward the request limit; T28 shows it for a number never issued only. On 60 random streams of mine (a) shows on 4 and (b) on 10, and VT5 and VL5 report them, so the invariants stand behind both. One account that is not open in T30, and one row more in T28, would close both.
10. Faults of the base, not of this branch: `proof-design.md` §2 "none of 1, 2, 3, 4 and 5" is stale, and `rules-design.md` §6.3 lacks a comma before "`mid-year-rule-design.md` §6".

## What I ran

My model is in `model/` (its `README` says how to run it). It extends the version 10 inspector's model and was finished before I opened the author's Python, vectors or page.

| Run | Result |
|---|---|
| My model against the 40 worked examples | 1,073 comparisons, 0 differ, no invariant violated |
| The same model on the 31 examples of version 10 and the 65 of version 6 | 872 and 1,778 comparisons, 0 differ |
| My model on the author's 40 vectors | 3,315 records, 0 differ, no invariant violated |
| The 60 numbers of `vectors.json`, by a function of my own | 60 of 60 agree |
| My 240 random streams, seed 1000, against the author's two models, with restarts | 58,581 records, 9,662 barriers, 7,065 legs with a number, 0 differences, 0 violations |
| In the same run: a request refused for its number, replayed with a wrong issuer | 1,112 refusals; both leave the same tables but for the code. This is the comparison in which an earlier run of the author gave 4 violations. With my own judge there are none, so I agree that the fault was in his checking program |
| In the same run: "the date of a request ends the number" | shows on 6 of 240 streams, since I aimed them at a lost TICK at the turn of a month (the author: 1 of 400) |
| Requirement lines, by script | 2,981 became 3,174; none lost, none twice; 193 new, all `[ ]`; 143 changed, no marker changed. The page's table of 143 lines names exactly the lines of the diff |
| The author's `examples`, `planted`, `vectors`, `raised` and `tokens_docs.py lines`, `facts`, `planted`, on a copy | The same numbers as on his page |
| His `tokens_world.py` | The same counts and the same digest (`134cbef0…92b7`); kinds 76 to 84 as stated |
| His `compare 200 0`, and `compare 200 1000` with seeds that he did not use | 400 streams, 100,639 records, 28,398 restarts, no difference and no violation (both end with code 0) |
| His `misreadings 80` | 70 misreadings, each breaks an example, 69 show on the 80 streams, 12 pass every invariant on the streams looked at: as on his page. The command ends with code 1 because "the date of a request ends the number" shows on none of the 80 |
| Rust tests `--lib`, `proof-core`, `proof-errors` at `ace46660` | **Built, not run.** The build ended with code 0 on 30 December. The run waited for the machine lock until 31 December and never got it; I then withdrew it (see "Second look") |

### Errors that I planted

**In my model: 41 wrong rules.** The examples show 39 of them and the vectors 36. Two show in neither, the two of non-blocking 9. Of the 41, 17 pass all my invariants, both over the examples and over the vectors: 6 change only which code a declined request gets or decline the last cent, 6 refuse a `CREDENTIAL` that is well formed or accept one that is not, and 5 are about ends, months and the request limit that those streams do not put at a barrier in the right place. The random streams bring two of these last five in front of an invariant.

**In the documents: 24 wrong facts at once**, 12 of them in requirement lines. The author's `lines` check says ok, and `facts` finds one, the bytes of the issuer's mask in engine §12.1. The other 23 pass. Among them: `TOKEN-033` with code 10 for 9, `TOKEN-037` with 9 for 10, `TOKEN-040` with code 6 for a late virtual card, `TOKEN-050` with "add" for "subtract", `OPS-129` with scratch value 7 for 6, `PROOF-1465` with 5,000 for 4,000, and "three tokens" on the decision page. "230 numbers and names agree" is true and says nothing about the rest. The requirement lines rest on reading, and on the tests that will cite them.

### Are the author's two models two?

In part. What is new is written in two ways: model A keeps records and follows the lines, model B stands as a door in front of its version 10 model and works on the bytes of the slot. The number, the decision, the settlement of a virtual card and the end of a month share no code. Below that each extends its own chain of older models. They share one author, the examples, the streams, and an invariant checker that takes its bookkeeping from model A. A misreading of the text by the author would be in both. My model is the check on that, and it found none.

## The hard places

1. **Spending more than the limit.** Holds. Two requests in one step: the amount falls at the decision (T11). A repeat uses nothing (T16). A request beyond the log uses nothing (T18). A decline for credit uses nothing (T13). A kill between decision and commit spends once (T19). An end and a new issue give no fresh money, because a second issue has no effect. When the issuer is late a virtual card gets 7 and moves neither of the network's sums; a request with a bad token raises `network_next` at most. What is charged is not bound: T23 says so.
2. **Leaving the number out.** Stated first in design §9, in T34 and on the decision page under what is given up. I found no sentence elsewhere that promises more. What the controls are then worth: they stop a merchant, or a thief of a merchant's file, who uses the number as it stands. They stop nobody who knows that the account can be read off it.
3. **The engine's lost check.** B4.
4. **An account that is not open.** The author is right that no "no effect and counted" rule exists. `LIMIT-010`, `LIMIT-016` and `WIRE-134` say the opposite, and no counter exists. A stranger who can write a `CREDENTIAL` can end a number before it is issued, which loses it for the year, or issue it first with values of his own. Design §9 and HR-T10 say so.
5. **Forward only.** Out of order, repeated, and an end of a number never issued agree with my model. An expired number is usable until the next step (T31, T32). A third token cannot be named. A run that needs a ninth digit is refused at the start (T39); with eleven issuers or more it cannot occur.
6. **The keyed value.** The field lies inside the message that version 10 already covers, so there is no second layout. A value for another amount, merchant or number is wrong (T08). One key serves every number, so "another token's key" does not exist (HR-T15).
7. **The misreadings that pass every invariant.** Named in proof §18.6 and each caught by an example. I planted five of his fourteen marked rows in my own model (the open account before the number, the network seeing that a virtual card has ended, the last cent, another merchant as a bad number, the controls before the request limit), and my invariants are silent on the same five.
8. **Rust.** Not run; see the table above and "Not verified".
9. **Later areas.** Design §12 is precise enough for reversals, for cards resolved in front of the engine and for kinds of authorization. It is not for limits by entry method (non-blocking 7).

## Where the text was silent or double

B1, B2, B3 and non-blocking 2, 4 and 7. Nothing else stopped me while I wrote the model.

## The review of the draft

The page `REVIEW-OF-DRAFT.md` has 35 findings. I looked for each in the text: every one is settled or stated where the page says. I would have expected these beside them:

- What the network counts for a refused token and for a late virtual card. The draft is silent; the text settles it (T07, T09, T25).
- A late token on an account that is not open is approved (T27). The text has it; the review does not name it.
- The draft cites a public overview of tokens by the body that owns the framework. The design's list of sources drops it without a word.

## Outside sources

| Statement of the design | What I found |
|---|---|
| Mastercard Rules 6.1.4: the network allocates tokens, holds the mapping, and a cryptogram that is present has to be validated | Confirmed. The network allocates "unless" it approved otherwise |
| 9.2.4: a token is used for the purpose it was made for | Confirmed for operators of device wallets only. The design uses it for all three kinds; for kind 3, online checkout, no source was found |
| 9.3.1: a token on file is between that cardholder and that merchant | Confirmed |
| 6.6: a virtual account has no plastic and cannot be read electronically | Confirmed |
| §14, "No control is described", and the page: single-use controls "not in the text" | **Contradicted in part.** 6.6 knows single-use consumer virtual numbers and asks the issuer to mark them in its answer with merchant advice code 41. The Transaction Processing Rules name the same value. No text describes a limit by amount or merchant |
| Transaction Processing Rules, definitions: the check digit, the vault | Confirmed; the vault "may" also map and validate |
| The same: the cryptogram of a declined request must not be sent again | Said for requests that the merchant starts, not in general. The design states it in general |
| The same, 2.2.2: who answers for the issuer validates chip cryptograms and authentication values | Confirmed |
| Security rules: nothing taken | Consistent; I searched them and did not read them through |
| The framework for tokens: not opened | The text says so |

Every number rule carries a house rule label (HR-T1 to HR-T15), and I found no sentence that claims a source nobody read.

## The forks

| Fork | Small case | My view |
|---|---|---|
| 1. A `CREDENTIAL` before the account is opened | Card of 100.00 issued at 23:00, account opened at 23:10, purchase of 60.00. As written: approved, 40.00 left. Otherwise: declined, and the card never exists | Agree. It departs from the rulings page, and the page was mistaken about the tree |
| 2. The card's own number cannot be ended | A lost card's number is typed for 80.00: approved | Agree for this version. A specialist will call it the largest gap, since blocking a lost card is the first thing an issuer does |
| 3. No number means the card itself | 50.00 left on the virtual card; 500.00 asked for without the number: approved | Agree, as long as it is said wherever controls are praised |
| 4. Late issuer: a virtual card gets 7 | 20.00 on a good card: declined | Agree. An issuer that wants its virtual cards to work on such a day would give the network a copy of the controls |
| 5. What was approved is gone | Pump approves 100.00, charges 40.00: 0 left, not 60.00 | Safe, and unlike life. An issuer gives the rest back. Reopen it with reversals |
| 6. The limit binds approvals, not charges | Approved 100.00, charged 250.00: 250.00 posted | Agree. The remedy in life is a dispute |
| 7. Keyed, on file, online only | A clerk types the number: good | Agree. "Keyed" covers telephone orders |
| 8. The number before the open account | No money differs; the code is 9 and not 3 | Agree |
| 9. A wrong check digit gets no answer | A mistyped number for 30.00: no reply, where a real network declines | A specialist will object. Cheap to change later |
| 10. A token on file carries no proof | A stranger with the number asks for 30.00 as that merchant: approved | **Ask a specialist about this one first.** Only the merchant's number protects it, and here the merchant is a claim of the record |
| 11. No change of version during a year | None | Agree |
| 12. Refused numbers count toward the request limit | Limit 4: four guesses by a stranger, and the holder's 1.00 is declined with 5 | Agree, since version 10 does the same. It lets a stranger lock out a cardholder |

## What will collide at the merges

Heads as I found them: v6 `0228d4dd`, v7 `8836746e`, v8 `0b46ff5a`, v9 `c9e66137`, v11 `78a76198`, v13 `ccd471e2`. The heads of v9 and v11 have moved since the page was written, so its table is out of date for both.

| Branch | Ids of this lane that it uses too | Lines that both change |
|---|---|---|
| v6 | none | 89 |
| v7 | `SETTLE-094` | 99 |
| v8 | `TICK-047`, `-048`, `WORLD-602`, `-603`, `SETTLE-094` | 113 |
| v9 | `WORLD-602` to `-623`, `TICK-047`, `RUN-240` to `-243`, `SETTLE-094` | 113 |
| v11 | `PROOF-1434` to `-1460`, `WORLD-602` to `-628`, `TICK-047`, `-048`, `RUN-240` to `-244`, `SETTLE-094` | 114 |
| v13 | `SETTLE-094` | 99 |

- **Other numbers.** Mutation kinds 76 to 84 against 60 to 79 (v9) and 60 to 82 (v11). Draw concerns 20 and 21 against v11. World property W23 against v8, v9 and v11. Engine §12, world §16 and proof §18 against v8, v9 and v11. Stream rank 8, here the `CREDENTIAL`, is the refund's rank on v9, and rank 7 is the advice here and the reversal on v7, v8, v9, v11 and v13. Defective subject D39 and claim T1 are free on all five.
- **Sentences that become untrue once 7, 8, 9 and 11 exist.** Every list "1, 2, 3, 4, 5, 6, 10 and 12"; "Eight rules versions" and the array of eight; design §11 "A run with `R = 11`, which this tree does not have"; the lists of record kinds in `TOKEN-021`, `WIRE-020`, `STANDIN-018` and `RUN-240`; "the first 75 those of version 10", "76 to 84" and the count 84; what `unknown_kind` offers at 6, 10 and 12; `TICK-047` "as at `R` = 10"; "no stream produces 9 to 14" and "11 to 14" in `rules-design.md`; design §9 and §12 on reversals and refunds. "10 or 11" and "6 to 11" stay true only where version 11 leaves the line alone.
- **Left free, as asked:** APPROVAL byte 1 bit 7, AUTH `39` and `46..48`, payload `22..24` and `33..38`, codes 11 to 14. No later area's rule is written here.

**Rust places beyond the author's list** (under `gym/card-year/`): `src/wire/record.rs` 34 and 49, `src/wire/plan.rs` 239 to 250, `src/wire/layout.rs`, `src/proof/digest.rs` 161, `src/proof/check.rs` (many tests for version 2, and 621), `src/world/check.rs` 500 and 512, `src/world/mutate/edit.rs` 166 and `targets.rs`, `src/world/manifest.rs` 72, `src/settle/settlement.rs` 237 and 400 to 414, `src/run/assemble_tests.rs` 61, `oracle/src/plan.rs` 47, `oracle/src/record.rs` 93, 170 and 189, `oracle/src/legs.rs`.

## Not verified

- No line of version 12 was tested against a Rust program; none exists.
- The digest of `credentialed` and the counts of its floor come from the author's generator alone. I reran it and wrote no second one.
- The security rules were searched by word and not read through. The framework for tokens was not opened.
- That `PROOF-1451` can be met by the streams of the suites. A count over them would show it.
- My model stands on earlier inspectors' models. A misreading of versions 1 to 10 that they share with the text's author would not show.
- No Rust test was run on this text. By search, two tests read a design document: `proof-errors.rs` 164 and `proof-core/versions.rs` 606. The passages that they read are byte for byte the same at `8834ce61`, `ace46660` and `91d6a398` (compared by SHA-256), so the change of the documents cannot alter their result.

## Second look

31 December 2026, head `91d6a398` (three commits after `ace46660`). The model of this section is in `model/second-look/`. I built the joined tree in my scratch directory, version 10 at `7d730d73` with the author's `onto.py`; it reported no place missed.

### Verdict: MERGE

Code lanes may start from this text **once it is joined over the final version 10**, and not from the branch as it stands. On the branch the lines of version 10 are still the old ones, and `ENGINE-OPS-107`, `-108` and `-110` say "10 or higher" again and contradict version 12. In the joined tree those three are gone and I found no contradiction. One clause is still missing in the proof leaf (B4 below). It has to be added before the proof lane starts and holds up nobody else.

### The blocking findings

| | State |
|---|---|
| B1 | Closed. `OPS-080` ends at 11 and `OPS-129` is its counterpart |
| B2 | Closed. `WORLD-509` is in the table of exceptions |
| B3 | Closed. `WORLD-645` says when W11 is reported for a `CREDENTIAL`, §16.5 says it too, and `rules-design.md` §3.2 has the row for kind 12 |
| B4 | Closed for an operator that never asks for the kind of its slot. One clause short for an issuer that asks on a `CREDENTIAL` and forgets it on a purchase |

**B4, my table again, on the new wording** (`model/second-look/mask_test2.py`). The cells name the faulty operator that is seen:

| Record | Full | Open with numbers | Open without numbers |
|---|---|---|---|
| Issue of a token, class 1 or 2 | none | none | network |
| End of a token, class 1 or 2 | none | network | network |
| Issue of a virtual card | none | none | issuer |
| End of a virtual card | issuer | issuer | issuer |
| Purchase in time | none | issuer, given the right notes | none |
| Purchase, late | none | none | none |

*The missing clause.* The test calls each operator alone, so nobody has written `op_scratch` before the issuer gets the purchase, and §18.3 does not say what stands there. With zeros the issuer logs code 4 (`OPS-131`), approves nothing, and the purchase shows nothing over any content. The author's `singles` does not see this, because his model works the notes out itself. *Smallest change:* in §18.3, "the purchase carries the notes that the operators before it leave: `op_scratch[0]` 1, `[1]` 1 in time and 4 late, `[2]` 1". `PROOF-1463` should also ask that the faulty issuer is seen by the purchase as well as by a `CREDENTIAL`.

### A leg with a bad number and a wrong value

I changed my model from the text (`FRONT-025`, `TOKEN-080`, VF1 to VF4, VS5). It agreed with every example at the first run, the reworked ones included (T08, T09, T14, T25, T28, T29, T30).

**The order is right.** A number of the wrong form and a wrong value have the same reason at the same operator, so nobody can see which was tested first. A number of the right form that is not good can only be judged with the account's slot, and the point of the new rule is that a forged leg does not reach it.

**What a sender without the key learns** (`model/second-look/closed_door.py`):

| He sends | Never issued | Good | Ended |
|---|---|---|---|
| A wallet token, contactless, with any wrong value | dead letter | dead letter | dead letter |
| A wallet token, swiped or online | 9 | 9 | 9 |
| A virtual card, confirmed checkout, wrong value | dead letter | dead letter | dead letter |
| A virtual card, typed or online without confirmation | 9 | approved | 9 |

So he learns nothing about a wallet token any more. Under the old rule the codes 8 and 9 told him whether it was good. He still learns it for a virtual card, and for the two kinds of token that are good without a value, by claiming, and pays with the cardholder's request limit. The text says that such a use is possible (design §9) and that it can lock an account (§5.3).

**What a virtual card gains and loses.** I agree with the author's two points. There is a third, a gain that he does not name: a damaged confirmation takes no log entry, so the same request sent again whole is answered. In my model it is a dead letter first and then an approval, with 100 taken from the card once. Before, the refusal stood in the log and the good request was taken for a repeat. The remaining loss is that a merchant with a damaged value hears nothing, and has to send again by himself.

### Siblings of the blocking faults

**I found no further fault in 60 lines, so nothing in this sample forces the rest to be read before the join.** The author kept no list of the 489 lines that he did not read, so I could not draw from exactly those. I took the older lines in the joined tree that have no bound below 12 and name something that version 12 touches (1,171 by my own pattern), and drew 60 with a fixed seed: 28 from proof, 18 from engine, 14 from world. I left the rules out because he read most of his lines there. Some of the 60 will be lines that he had read. All 60 hold at version 12 or do not reach it.

A random draw is a weak probe for a rare fault. So I also read the 76 lines of the same pool whose wording could shut version 12 out (kinds "1 to 7", `secondary_value`, bytes `48..64`, ranks, "reserved"). None contradicts it. The unread remainder is still unread. The author should write down which lines he has read, so that the next reader can take the others.

### The other findings

1 to 7, 9 and 10, and the sources: **accepted as fixed**. For 9, both wrong rules that nothing showed now break an example, T30 and T28. The author also mended the byte of `last_settle_ns` in `TOKEN-067` and `-070`, a fault that I had missed.

8: **accepted as partly fixed.** I planted 23 of my 24 prose errors again; the sentence of the last one is gone. The checks notice 9, where they noticed 1. Of the 12 in requirement lines they notice 7. Still unnoticed there: the sign of `card_left` and the kinds that end a card in the engine lines, the direction of the state in the engine line, "less than" against "at most" in `TOKEN-057`, and a bound in one world line. The Rust tests will have to hold these.

### What I ran at `91d6a398`

| Run | Result |
|---|---|
| My model against the 40 examples | 1,092 comparisons, 0 differ |
| My model on the 40 vectors | 3,322 records, 0 differ, no invariant violated |
| 150 random streams of my own (seed 9000) against the author's two models | 37,747 records, 5,914 barriers, 4,528 legs with a number, 0 faults |
| The same 150 streams with the refused legs left out | 2,298 legs, 1,278 of them with a number: same tables at every barrier, same egress |

**Rust.** My run of 30 December never got the machine lock, so there is no log to read. I withdrew it from the queue, since the two passages that tests read did not change (see "Not verified"), and removed the build output.

### Not verified in this second look

- No Rust test was run.
- I read the joined tree where it bears on version 12 and did not inspect version 10's final text.
- I did not open the outside sources again.

