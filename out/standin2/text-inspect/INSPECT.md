# Inspection of the text of rules version 17, stand-in completed

**Verdict for `f0e62f16`: DO NOT MERGE.** (The verdict for the later head `b51bf9ff` is in the section "Second look" at the end.) Two requirement lines have to change first, by a few words each. The rules themselves held: my own model, built from the text, agrees with every worked example, with the author's 100 vectors and with both of the author's models.

Inspected: `cc/standin2-text`, commits `792f11d5..f0e62f16`, on 30 December 2026. The paths below are under `docs/intent/gym/card-year/` where nothing else is said. "The issuer" is the bank that issued the card, "the network" is the card network that answers when the bank does not.

**The worktree moved while I inspected it.** Since about 19:24 the worktree has had uncommitted edits in 14 files that are not mine. They came after a draft of this page was in the notes directory (from 18:55), and they answer findings of it, in places in its own words: `STANDIN-027`, `STANDIN-162`, new invariants VS12 to VS15, examples S122 to S127. I saw parts of that difference and did not inspect it. Everything below is about commit `f0e62f16`, and I checked every quoted sentence again in a clean clone of it. The new edits need their own check, above all the four new invariants. That difference also changes two older places that I had not listed: the opening paragraph "What no record says" of `rules/stand-in-specs.md`, which at `f0e62f16` still says for all versions that no line speaks of a request that both parties answered, and `ENGINE-SETTLE-091`, which has the same word "no `ADVICE`" as B1.

## Blocking findings

**B1. Two lines in force say opposite things about a report that names a wrong amount.** `rules/stand-in-specs.md`, `STANDIN-027`, holds "where `R` is 6 or higher" and defines bit 2 of `APPROVAL.legs` as "an accepted `ADVICE` was received". `rules/stand-in-complete-specs.md`, `STANDIN-136`, forbids at 17 that an accepted `ADVICE` with another amount than the recorded one changes any byte. After such a report the bit has to be 1 by the first line and 0 by the second. I know it from reading both; examples S35 and S39 at version 17 and S110 follow the second. *Smallest change:* in `STANDIN-027` write "an accepted `ADVICE` was received, where `R` is 17 or higher one to which `STANDIN-135` applies". (Bounding the line at 16 and writing a counterpart does the same.) I read every other older line that says "or higher" without an upper bound and found no second contradiction of this kind.

**B2. `STANDIN-162` (invariant VS11) does not say as of when an amount is taken, and under one reading it reports a correct program.** The line compares the network's sum with "the sum of the recorded amounts of these", judged at a CHECKPOINT. A recorded amount can arrive after the step that ended the block. The stream that shows it (`model/vs11.py`): a request is approved by the network at 09:00 and reported at 09:10, its record leg is missing, an answer in time comes at 12:00; the midnight step ends the block and counts one break, because the recorded amount is still 0; the record leg arrives at 01:00; then a CHECKPOINT. `standin_breaks` is 1 and that is right. With the amounts of the CHECKPOINT the line wants 0. With those of the step it wants 1. The author's Python freezes the amount at the step; the line does not say so. A checker built from the line can therefore fail a right program on `hostile-standin-days`, never on a well-formed stream. *Smallest change:* "or from the sum of the recorded amounts of these, as they stood when that step was applied".

## Findings that do not block

**N1. The text says that no invariant sees a late yes that reserves nothing. One does.** Places: `proof/proof-design.md` §17.6 ("A late yes that reserves nothing passes them all"), §17.5 (the row "A late yes reserves nothing … The invariant checker misses it"), `rules/stand-in-complete-design.md` §14 (first item of the list of sixteen). `INV-023`, as this branch rewords it, wants `recon_breaks` 0 at every barrier of a well-formed stream, and `PROOF-186` has the checker report it. I ran the misreading on the author's own well-formed stream `standin-days`: `recon_breaks` is above 0 from the first barrier that can show it (record 101 of 12,214) and 148 at the end; the right model has 0 at the end. The author's Python judge never evaluates `INV-023`, which is why it saw nothing. *Smallest change:* take the item out of the list of sixteen, and in §17.5 and §17.6 say that `INV-023` sees it in a well-formed stream. The example that §17.6 needs can be "a late yes that is taken without a look at the request limit".

**N2. Seven errors of mine in the treatment of the late answer pass every worked example, and two of them pass everything there is.** They are in the table under "Hard place 1". The one that matters most is L4: the place in the log is taken modulo 16, which is what a masked shift of a 64-bit word does with a request number outside the window. A stale late answer then confirms a newer purchase and reserves credit for it. `STANDIN-127` forbids it, but no example, vector or stream that I tried shows it. L1 is also easy to make in Rust: the credit left is read as an unsigned number, and an account over its limit reserves without end; only the comparison with the oracle sees that. This is the first of the non-blocking findings I would close. *Smallest change:* add the five short streams of `model/five_streams.py` as examples. Together they catch all seven. Their values, equal in my model and in both of the author's:

| Stream (limits and parameters of the examples file) | After it |
|---|---|
| E1: limit 10,000. Request 0 for 20,000, late, with its record leg and report; TICK 01:00; request 1 for 5,000, late; late answer to it for 5,000 | `open_to_buy` −10,000, log entry of request 1 is 6, `holds_window` 0 |
| E2: limit 100,000. Requests 0 to 16 in one hour; 0, 15 and 16 late; 100 each, request 16 for 5,000; late answer to 16 for 5,000, then to 15 for 100 | log `0xC111111111111116`, `holds_window` 1,500 |
| E3: limit 50,000. Request 0 for 20,000, late; a late answer with `answer_ms` 0 | entry 12, `holds_window` 20,000 |
| E4: the same behind the TICK of 01:00, the late answer stamped 00:54 | entry 12, `holds_window` 20,000 |
| E5: limit 50,000. Request 0 for 5,000, late, with its record leg; late answer for 25,000 | entry 12, `holds_window` 25,000 |

**N3. A cheap invariant for the late answer is missing.** The relation, for each account at every barrier: `AUTH[28..32]` (`holds_window`) equals the sum of `APPROVAL[4..8]` (`request_amount`) over the log entries 1 and 12. It is judged where each of these approvals has bit 0 of `legs` and no late answer in the stream names another amount than its request. What it catches is under "Hard place 1". It needs no engine change and no new byte. Three smaller ones are there too (X2 to X4).

**N4. A failed card check: two places say that it never marks a block, and version 10's text says that in time it does.** Places: the last sentence of U1 in `rules/stand-in-complete-examples-waiting.md` ("An open block is not marked by such a refusal, whatever the answer time: no issuer answered") and the row "The front of the path" in design §17. In `cc/fop-text`, front-of-path design §5.1, a failed check of a request that is in time is refused by the issuer itself, with code 8. By this text's own HR-S20 a refusal by the issuer in time is an answer and marks. *Smallest change:* limit both sentences to late requests.

**N5. Design §11, "The other 53, among them every example with a late request that stays inside one day, hold as printed", is not true.** S35 and S39 have a late request inside one day and change; the table beside the sentence lists both. *Smallest change:* add "but for the two whose report names another amount".

**N6. Design §16 on a year that changes from 6 to 17 does not name the condition that `cc/year-change-text` would test it by.** Neither text offers the change, so nothing contradicts in effect. But §3 there, condition 4, demands that fields of both versions keep "their place and their meaning" and says that a version which gives another meaning to bytes in use cannot be changed into. AUTH byte 38 is such a byte. This text answers "yes, at a midnight barrier later than `START_NS`", because the byte is 0 there. *Smallest change:* one sentence in §16: "Condition 4 of the year-change design is not met by the layout, only by the value 0 at that barrier; a text that offers the change has to widen that condition."

**N7. A run that raises only one limit is refused.** `STANDIN-097` fills in 75,000 and 8 for the days that are not named, and `STANDIN-094` and `-095` refuse limits that fall. So a user who sets `STANDIN_DAY_SUM` to 80,000 alone gets a refusal over a number he never gave. It is consistent. *Smallest change:* a sentence in design §2.

**N8. In the Business row of design §19, "4, 6, 6, 6 recommended" is both.** The source gives these numbers as the least and as the recommended ones.

## Hard places

### 1. The sixteen misreadings that pass the author's judge

All sixteen break a worked example. The relations were tried on the saved table at each barrier:

- **X0**: `WORLD[28..32]` = 0 (`INV-023`), where the stream meets the condition of that line.
- **X1**: the relation of N3.
- **X2**: `AUTH[28..32]` is 0 or at most `AUTH[8..16]` read as signed.
- **X3**: `AUTH[0]` = 0 implies `AUTH[28..32]` = 0 and no log entry 1 or 12.
- **X4** (needs the input as well): each log entry 12 and each `response` 12 has an accepted late answer of the account's own issuer before the barrier.
- **X6**: `APPROVAL[49]` = 6, `APPROVAL[48]` = 2 and bit 2 of `APPROVAL[0]` clear imply bit 0 of `APPROVAL[50]`.
- **X7** (two barriers): bit 5 of `APPROVAL[50]` is never taken back.
- **X8** (needs the input): bits 0 and 2 of `APPROVAL[0]` both set imply an accepted `ADVICE` that names `APPROVAL[4..8]`, or one that came before the record leg.

None of them reports the right model: X0 to X4 on 24 streams from the author's generator and on 6 short streams with a CHECKPOINT directly before and after each late answer, X6 to X8 on the 24. (An X5 that I tried caught nothing.)

| Misreading | Examples that break | A cheap relation catches it |
|---|---|---|
| A late yes reserves nothing | S73 and ten more | yes: X0, X1 |
| It reserves nothing and is not remembered | S73 and fourteen more | no |
| A second late yes reserves again | S80, S88 | yes: X1; X0 where its condition holds |
| The hold of a late yes waits for the report | S73 and eleven more | no |
| No look at the credit | S75, S77, S80, S88 | yes: X2 |
| No look at the credit reserved in the window | S88 alone | yes: X2 |
| No look at the request limit | S112 alone | no |
| No open account needed | S81 alone | yes: X3 |
| A late answer of any issuer counts | S83 alone | yes: X4 |
| A late yes for exactly what is left is a no | S80 alone | no |
| A late answer for another amount is no answer | S76, S80, S115, S120 | no |
| A late answer without a log entry is a dead letter | S84, S85 | no relation on the table; but `PROOF-050` wants 0 dead letters in a run of a well-formed stream, and `standin-days` has 58 such late answers |
| The mark takes the place of the other flags | S109 alone | yes: X6 |
| A report takes the mark back | S104, S108 | yes: X7 |
| A report of a higher amount counts | S110 alone | yes: X8 |
| Version 6 knows the late answer | S118 alone | no |

So nine of the sixteen are within reach of a cheap relation. The other six that no relation and no count of dead letters sees need the issuer's books, the oracle or an example, as design §14 says. Eight of the sixteen hang on one example each; those examples must not be thinned out.

My own fourteen errors in the treatment of the late answer, planted in the author's second model:

| | Error | Examples that break | Author's judge | Vectors that differ, of 100 | `standin-days` or four of its mutations | Cheap relation |
|---|---|---|---|---|---|---|
| L1 | The credit left is read unsigned, so a negative one is huge | none | no | 2 | yes | X2 |
| L2 | It reserves the recorded amount and not the one named | S76, S80 | no | 3 | not run | X2 once |
| L3 | The sixteenth log entry is out of reach | none | no | 1 | no | no |
| L4 | The place in the log is taken modulo 16 | none | no | 0 | no | no |
| L5 | A confirmed approval is given back to the network's sum and count | S73, S88, S105, S113 | VS7, VS9, VS11 | 21 | not run | no |
| L6 | A late yes sets the bit "report received" | S73, S105, S115 | no | 11 | not run | no |
| L7 | The network's sum is taken from the credit as well | S80 | no | 3 | not run | no |
| L8 | At the request limit the last allowed request still gets its yes | S112 | no | 7 | not run | no |
| L9 | A late answer whose `answer_ms` is in time is ignored | none | no | 0 | no | no |
| L10 | A late answer stamped before the last step is ignored | none | no | 5 | no | no |
| L11 | Beyond the log a late yes still reserves | S84 | no | 4 | not run | X1 |
| L12 | A late yes above the amount of the request is a no | none | no | 0 | no | no |
| L13 | A late yes above the network's greatest amount is a no | none | no | 0 | no | no |
| L14 | A late no gives one counted request back | S112 | VL4, VL5 | 10 | not run | no |

The examples catch seven of fourteen, the author's judge two. **L4 and L9 are caught by nothing**: no example, no vector, not one of my 60 random streams, and not `standin-days` with four of its mutations. L3 is caught by one vector alone. The streams of the suites never have sixteen requests of one account in an hour with a late one at the edge.

### 2. Every pairing of the two answers

I rebuilt the table from the requirement lines (`model/pairing.py`): the network approved, refused for one approval's greatest amount, refused for the sum, refused for a failed check, answered beyond the log, was not needed (in time), or had nothing to answer; against a late answer that is yes, no, yes for another amount, never, twice, no and then yes, forged, or before the request. Every cell has a state, flags, a hold, money and what each party is told, and equals design §7. The table there has no rows of its own for "refused, twice" and "refused, forged"; `STANDIN-127` covers both, and nothing happens.

### 3. The two facts without a source

If only the first is true (the issuer learns that it was late and not what the network said), the issuer must treat all its late yeses alike. Reserving on all refuses a later purchase wrongly: $500 left, $250 refused by the network and approved late, then $400 is refused for a purchase that never took place. Reserving on none is version 6, and record kind 17 and code 12 fall away. The text says this in design §7 and in the decision, element 4 and "What would reopen the selection".

### 4. After the next settlement step

Both sides of the step, two answers inside one step in both orders, and a stop between them are in S80, S81 and S85 to S88, and my model gives the printed values. A restart has to bring back the log entry 6 or 12, `holds_window` and byte 38; these are in the image. `complete_world.py` and my run on `standin-answers` agree that the stream has many images of the needed kind: of at most 1,286 images, 160 have a 6 that the next record turns into 12, and at least 160 have a 12. With kills spread evenly, 75 kills miss the first kind with a probability of about one in twenty thousand, so the floor of `PROOF-1394` is safe.

### 5. The block of four days

An answer in time ends the count at the next midnight, day 4 ends it in any case, and a silence then starts at day 1 again (house rules, and labelled so). With the midnight step at the end of a block missing, the greatest sum I could bring about on one UTC day is 124,999 cents, 74,999 above the limit of day 1, which is the author's figure. The count cannot pass 31: every limit is at most 31, limits never fall, and an approval needs `count + 1 <= COUNT(d)`. The highest byte is then `7 × 32 + 31` = 255. No stream of 260 left the range. That limits never fall is stated as a house rule against Canada's printed table (6, then 5 on day 4) in design §9 and §19.

### 6. Version 6 under it

Of the 68 examples of version 6 that play a stream, exactly the 15 named ones change, with exactly the printed values, and 53 hold. Thirteen are forced by the block or its end, S35 and S39 by the rule on a report's amount. On 260 streams of mine in which every answer is in time, versions 6 and 17 give the same bytes.

### 7. The comparison when a block ends

A difference without a lost report is easy to build: a report that comes after the midnight that ended the block; a silence that outlasts the block; a request beyond the log; a record leg that is missing or disagrees. So "a break is counted and does not fail the run" is right. What no check can tell apart is a lost report and one still on its way, and a lost report and one with a wrong amount. The text says both.

### 8. The examples worked by hand alone

T1 to T14 agree with `cc/v7-text` as it stands. Version 7's invariant VP2 demands `response` 1 and `flags` 0 on a reversed approval and will have to admit 6, 12 and bit 5; T8, T9 and T11 say so. U1's first part agrees with `cc/fop-text`; its last sentence does not (N4).

### 9. The kill suites

As far as I read, they ask nothing of the engine that it does not have: explicit kill plans, edited streams and the operator's scratch bytes exist at version 6, and settlement reads the network's bytes behind a drained pipeline as it already reads others. They are written completely enough to build.

### The draft and its review

Finding 1 of the review falls away with the option chosen. Findings 2, 3 and 7 are closed (design §7; S76, S80, S81, S83 with `STANDIN-111`, `-128`, `-131`; VS9 and VS11 with their exemption for requests beyond the log, `STANDIN-093` to `-095`). The three departures from the draft are sound: reporting refusals costs no byte and changes no book; a block does end with a difference though no report was lost; and a change from 6 to 17 is possible at that barrier (N6).

## What I ran

Python 3 with `nice -n 15`, on 30 December 2026 between about 17:40 and 20:00, at a load between 40 and 58. For a few seconds four of my Python processes ran at once, one more than allowed.

| What | Result |
|---|---|
| My model on the examples of version 17 (`stated_v17.py`) | 48 examples, S73 to S120, 1,791 values, 0 differ. S121 is a manifest and I read it only |
| My model on the examples of version 6 at version 17 | 68 examples; exactly the 15 of the table differ, with the table's values |
| My model on the examples of version 6 at version 6 | 71 examples, 1,992 values, 0 differ |
| My random streams, my model against both of the author's (`random_v17.py 260 1000`) | 260 streams, 135,387 records, 7,383 barriers and a restart at each: 0 differences in the control records, egress, dead letters and tables; 0 invariants broken; 1,067 breaks; 20,445 late answers to a request already there, and 622 before their request |
| The same streams with every answer in time | versions 6 and 17 equal byte for byte on all 260 |
| The author's vectors through my model | 100 vectors, 16,733 records, 0 differ |
| The printed record of `STANDIN-112` | my encoder gives the same bytes and CRC `40B0FD5C` |
| The author's commands, rerun in a copy | `examples`, `raised`, `planted`, `vectors`, `change 40` (188 changes, 0 violations, 7 barriers of `START_NS` with a count), `compare 100`, `compare 48 1000000`, `compare 48 1000052`, `misreadings 100 0 2` (28 of 28 shown by a stream and an example) and `100 1 2` (26 of 27; the 27th, a step over two days counted as one, breaks an example and shows on no stream of this size, so the command ends with code 1, as his page says; the same sixteen pass his judge), `complete_docs.py lines`, `facts`, `planted`, `complete_world.py` (12,214 records, SHA-256 `7de8e0b2…b3f0f`), and version 6's `examples`, `lines`, `facts`: all others pass, with the numbers of the author's page. I ran `compare` on 100 streams where he ran 300 |


The author's two models are not two witnesses for the whole rule set. Both are by one author; each extends his own model of version 6 (the second wraps it), so an error that both share from version 6 would not show between them. The part for version 17 is written twice. My model is a third witness for all of it.

**What nothing noticed.** Of my 32 planted errors, 14 in the model and 18 in the documents:

- In the model, seven pass every example (N2).
- In the documents, 16 of 18 pass `complete_docs.py`: the greatest count as 30 instead of 31; the default sum 57,000 for 75,000; a block that moves on only while `d + k < 4`; a late yes that adds the request's amount instead of its own; the entries 12 left out of the window's comparison; one digit of the printed CRC; `UNREPORTED` as bit 4; a wrong counterpart in the list of older lines; one amount in the decision's table of cases; Canada's number for day 4; the greatest outage length; `unknown_kind` writing 17; 20 kills in the line where the design has 25; a wrong scratch value in an engine line; a late no stored as 7; `block_first` without the 1. It noticed a new line marked `[x]` and a changed older line. The author's page says that the wording of requirement lines is not covered; that is right, and it means that nothing but reading guards these lines until code exists.

## Requirement lines, by script and by reading

There are 221 new lines and 2,777 older ones. No id is lost and none is double. Every new line is `[ ]`. 61 older lines have another text, and they are the 61 on the author's list. No specs file names a card network. I read the new and changed lines and the unchanged lines of the four leaves that speak of the same bytes. B1 is the only contradiction I found, B2 the only line with two readings that matter. The rule at the head of `rules/rules-specs.md`, that a version the program does not follow yet is not counted, makes the reworded `[x]` lines right as they are.

Two devices of the text are unusual and work: one paragraph says that eleven older lines on `flags` speak of bits 0 to 2 at version 17, and one sentence in each leaf puts 17 into all lists of versions that end with 6.

**Allotment.** The new and changed lines name record kind 17, response code 12, AUTH byte 38 split 5 and 3 bits, LEDGER `28..30`, WORLD `32..36` and bit 5 of APPROVAL `flags`. That is what `out/vfinal/ALLOCATION.md` gives. Code 13 is named as unused. No other new byte, code, kind or slot kind is taken. The decision page reads cold; I found no narration in it.

## Statements about outside sources

Read as text: *Transaction Processing Rules* of 9 June 2026 and *Switch Rules* of 16 December 2025.

| Statement | Result |
|---|---|
| The four-day debit tables are printed for Asia/Pacific, Canada, Europe and Latin America as well as the United States, as the lowest limits an issuer may set | confirmed. The rulings page's earlier statement was wrong and has been corrected there |
| Canada's number falls from 6 to 5 on day 4 | confirmed |
| For a credit card in the United States no figure is printed | confirmed: "at or above" the defaults, without the defaults |
| The limits are called accumulative and, in the global text, daily | confirmed. The text says that this stands against its choice |
| The issuer is liable for what stand-in approves, if the network used the issuer's parameters correctly | confirmed |
| The general duty to reverse is 2.11.1; 2.11.4 covers single-message terminals; a hold is released within 60 minutes | confirmed |
| When day 1 begins, what follows day 4, how the issuer learns of the answer or of its lateness, which answer holds | the sources are silent, and the text says so |

I found no statement that a source contradicts.

## The twelve forks

The question for the specialist comes last in each.

1. **The limits add up over up to four days.** Follows the ruling. Four silent days with three purchases of $200 each allow $600 instead of $1,600. Cheap to reverse. A specialist may say that a credit card's limits are daily, as the global text has it. *Do the stand-in limits of a US credit card start again each day?*
2. **One answer in time ends the count at the next midnight.** Two slow days of $200 each and then a three-day outage: $600 for the outage here, $200 if the count ran on. A builder could end the count at once; then four purchases of $200 on a slow day come to $800 instead of $400. A specialist may object that a real network does not know "the issuer is back" as a rule of its limits. *Does contact with the issuer reset the count?*
3. **After day 4 a new count starts although the silence goes on.** Ten silent days allow $1,800 instead of $600. Kinder to the cardholder, worse for the bank. *What happens on day 5?*
4. **The figures**, $500 and three times $750, 5 and three times 8. Invented and labelled so; a setting.
5. **The bank is told that its answer was late.** No source. If it is not told, it reserves credit for purchases the network refused, until a report corrects it. *Is it told, and by which message?*
6. **It is told what the network answered.** No source. See hard place 3. This and fork 5 decide whether fork 7 can stand, so they come first.
7. **A late yes reserves credit only where the network approved.** With $500 left: $200 approved by both, then $400 is refused, rightly; $250 refused by the network and approved late, then $400 is approved, rightly. No other option gives both. It is expensive to reverse in results and cheap in layout. Right if 5 and 6 are true.
8. **A report with another amount counts for nothing.** $150 reported for $200: no hold is made, and the purchase is marked when the count ends. The other way holds $200 and hides the difference. A specialist may say that a bank would post what the report says and query it. Cheap to reverse.
9. **The bank compares, marks and repairs nothing.** One lost report of $200 leaves $200 of credit unreserved until the charge arrives. Most banks would reserve it on finding out. That is given up for a reason: the repair would hide the failure under test. Cheap to reverse.
10. **A late answer has no effect after the next hourly step.** With answers ten seconds late this meets about one request in 360, and the credit is then reserved when the report comes. It comes from the hourly step and from no payment system, and the text says so.
11. **Refusals are reported too.** No source. It changes no book, so nothing depends on it. Cheap to reverse.
12. **At the request limit a late answer is a no, even for the last request that was allowed.** With a limit of one request, an answer in time is a yes and the same answer late is a no; the credit is reserved when the report comes. It is one-sided: it never turns a refused request into a yes (0 of 13,414 states had `limit_next` above `network_next`). The least natural of the twelve and the dearest to reverse, but the harm is a reservation that comes later.

All twelve follow the rulings page or its working readings. I would have chosen none differently on the evidence in the text.

## Collisions at the merges

No `RULES-STANDIN` id is taken by any other text branch. The ids in the shared parts are, as the coordinator's page expects; the branch that moves is renumbered. Counted by script against each branch:

| Branch | Ids given twice |
|---|---|
| `cc/year-change-text` | 68: `ENGINE-RUN-235` to `-240`, `ENGINE-TICK-046` to `-049`, `PROOF-1378` to `-1418`, `WORLD-539` to `-555`; also world property W22 |
| `cc/v7-text` | 13: `ENGINE-RUN-235`, `ENGINE-SETTLE-093` and `-094`, `WORLD-539` to `-548`; also W22 and mutation kinds 65 to 68 |
| `cc/fop-text` | 128; also W22, mutation kinds 65 to 74 and draw concern 17 |
| the other fifteen text branches above version 6 | 115 to 138 each, in the same groups |

`WIRE-124`, `WIRE-013` and `WORLD-304` name the list of versions and are edited by every lane. The 16 in "6 to 16" changes if this version lands under another number.

## Rust

Only two tests read a document of the design tree: `gym/card-year/tests/proof-errors.rs:164` (a table of the proof design) and `gym/card-year/tests/proof-core/versions.rs:606` (the lines of `world-specs.md` with "scale `release`"). So the named targets are enough. My run of the three named targets was built without an error and had not had its turn at the machine lock when the second look was asked for; what became of it is there.

The author's list of places that will need a change is right as far as it goes. To add for version 17: `gym/card-year/tests/wire.rs:344`, `gym/card-year/oracle/tests/late_fee.rs:1165` and `gym/card-year/oracle/tests/approval_life.rs:1599` also list numbers that must be refused. None of them, and no other test I found, uses 17 as an unknown version or kind, so nothing breaks because of 17 itself; each list needs a neighbour such as 16 and 18. The tests that hold LEDGER `28..32` to zero (`oracle/tests/late_fee.rs:1508`, `oracle/tests/payments_with_settlement.rs:360`, `src/proof/check/tests/payments.rs:237`) run at versions below 17 and stay true.

## Not verified

- That a Rust program can be built from the engine and proof parts as they stand. I read them; nothing was built. The first code lane would confirm it.
- The kill suites, their floors and their run times: written, run by nobody. My estimate for `PROOF-1394` assumes kills spread evenly over the images.
- The five streams of N2 were played on three models and not worked by hand.
- The relations X0 to X8 were tried on a few dozen streams. That they never report a right program has to be shown on the suites' streams, above all X8 with damaged records.
- L2, L5 to L8, L11 and L14 were not run on `standin-days`, and six of its ten mutations not on any of my plants.
- The other fifteen text branches: ids by script alone. I read `cc/v7-text`, `cc/fop-text` and `cc/year-change-text` only where this text touches them, as they stood this evening.
- Whether anything the text calls silent is answered in a document that is not here, such as the network's authorization manual. A specialist or that manual would settle forks 1 to 6.

---

# Second look

Head `b51bf9ff`, one commit after `f0e62f16`. Written on 31 December 2026 from runs that ended before the laptop was suspended (30 December, 21:43) and one Rust run made after it woke.

**Verdict: DO NOT MERGE as it stands, for one phrase that the fix round left behind (B3). With that phrase changed: MERGE, and no third look is needed.** B1 and B2 are closed. The rules did not change, and my model agrees with the text and with both of the author's models at the new head.

## Blocking

**B3. The number of day cases and their definition no longer fit.** `proof/proof-specs.md`, the paragraph under "Stand-in completed (rules version 17)", still defines the *day cases* as "the examples S73 to S118". That is 46 examples. `PROOF-1399` now says that `card-year attack oracle` fails if it ran a number of day cases other than 52. By the two together the suite can never pass, or a builder drops S122 to S127, which are the only examples that catch seven of the planted errors. `proof-design.md` §17.3 has it right. I know it by reading and counting; the author's `complete_docs.py lines` passes over it. *Smallest change:* "the examples S73 to S118 and S122 to S127".

## The points asked

1. **B1 is closed.** `STANDIN-027` now takes for 17 only a report to which `STANDIN-135` applies. `ENGINE-SETTLE-091` and the paragraph "What no record says" are right as reworded. I went again through the lines of the rules, engine, world and proof leaves that speak of an advice, a late request, the counters or byte 38 and do not end at 16. I found no further contradiction. The lines that put `standin_count` at "byte 38" are covered by the paragraph "How older lines read here", and the world lines that say "is not 6" by the head of their part.
2. **B2 is closed.** With "as they stood when that step was applied" my stream and S127 give one break, and the line wants one. I see no second reading that reports a correct program: the report is bounded by "before the step", the amount by the step, and a `response` of 12 is written at the window close and not later. On 300 random streams, 8,818 barriers and 1,157 breaks, VS11 reported nothing on my model.
3. **N1 is closed, and the 13 are real.** I planted five of the thirteen in my own model: no trace at all, exactly what is left, the request limit, the mark that overwrites, the report that takes the mark back. Over 64 streams no invariant reported any of them, and examples break for each. As a control, "reserves nothing" is reported by VS12 and `INV-023`. The three that move the most money in ordinary streams:

   | Misreading | What it costs | Example that catches it |
   |---|---|---|
   | A late yes leaves no trace | the whole amount of each late yes stays free to spend again until the report comes; for good if the report is lost | S73, and 17 others |
   | The hold of a late yes waits for the report | the same from the next hourly step on | S73, and eleven others (counted in the first look) |
   | A late answer does not look at the request limit | the whole amount is reserved for a purchase that the issuer would not have allowed | **S112 alone**; it must not be thinned out |

4. **N2 and N3 are closed.**
   - *VS12: the author is right and I was wrong.* A request in time whose decision names 10,000 and whose record leg names 10,001, with a CHECKPOINT before the step, has 10,000 reserved and 10,001 recorded. My first form reports that correct program; `STANDIN-175` does not. On my 300 streams my form would have reported a correct program at 81 barriers.
   - *VS12 to VS15 hold.* I wrote the four from their lines and judged my model at the 8,818 barriers, of which 1,358 had something reserved and 751 an entry 12. Nothing was reported. `INV-023` was judged at only 131 of them, because most of my streams are damaged on purpose.
   - *My seven errors* now each break an example, and two are also seen by an invariant:

   | Error | Example | Invariant |
   |---|---|---|
   | L1, credit read unsigned | S122 | VS13 |
   | L3, sixteenth entry out of reach | S123 | none |
   | L4, place modulo 16 | S123 | VS12, VS15, VS5 and `INV-023`, on S123 with CHECKPOINTs inside the window; none on the two of 64 streams that showed it |
   | L9, `answer_ms` in time | S124 | none |
   | L10, stamped before the last step | S125 | none |
   | L12, more than the request | S126 | none |
   | L13, more than the network may approve | S126 | none |

   Each of S122 to S126 is needed: every one is the only example for its errors. S127 is the only one for the timing of VS11.
5. **N4 and the final version 10** (`cc/fop-text` at `7d730d73`): a leg that fails the check is a dead letter before any state of the account is touched. **No line and no example of this text assumes otherwise.** Its lines speak of *accepted* records, and such a leg is not one. Four places describe the rule and already say it as it is now final: design §7, the row "never saw it" with the sentence under the table; design §17, the row "The front of the path"; U1 in the waiting examples; and the sentence after U1. No line uses response code 8. For the joining step two things are left: the sentence of design §19 that a failed check "is not in this version" ends when version 10 stands under this text, and U1 can then be played and moved to the file that owns it. No round by the author is needed for that.
6. **N6: the two texts agree on the facts and not on one word.** Both say that byte 38 is 0 after a step that closed a day, that an outage which spans the change starts again on day 1, and that older approvals belong to no block. But `cc/year-change-text` at `79daa218` uses *possible* for "all conditions hold", and its table of later areas gives this version as "only with a rule for an outage that spans the change; not offered". This text says in §11 and §16 "possible" and "nothing has to be levelled". Not blocking, since neither offers the change. *Smallest change, at the join:* in §16, "possible only with a rule that says how an outage that spans the change goes on".
7. **The refusal in part is accepted.** A script that holds the wording of a requirement line repeats the sentence and proves nothing; the examples and the models do that work. But B3 is a relation between two numbers, and the script should hold it: the count of the examples in the definition against the 52.
8. **My model at the new head:** 54 examples, S73 to S120 and S122 to S127, 1,988 values, 0 differ (S121 is a manifest and was read). The 68 examples of version 6 change in the same 15. 200 streams, 102,838 records, 5,777 restarts, against both of the author's models: 0 differences, 0 invariants broken, versions 6 and 17 equal without anything late on all 200.

**Rust.** No Rust file changed between the heads, and the two passages that a test reads are the same bytes in both. The three targets ran at `b51bf9ff` on 31 December from 12:08 to 12:11, with no suspend inside: 826 passed and 2 ignored in the library, 234 passed in `proof-core`, 74 passed and 2 ignored in `proof-errors`, 0 failed. They test the program as it is, which does not know version 17.

**N5, N7 and N8 are closed.** One small thing is left over: the facet table of `rules/rules-design.md` still says "VS7 to VS11" where it is VS7 to VS15.

**Not verified in this look.** I did not run the author's scripts again but for `complete_docs.py lines` (3,002 lines, ok). Eight of the thirteen silent misreadings I did not plant in my model as his; five of those are my L3, L9, L10, L12 and L13. His count of 13 over 240 streams is his. Whether the Rust checker can evaluate VS12 and VS15 from the files it has was read, not tried. The scripts of this look are `second.py`, `plants2.py` and `s123.py` under `model/`.
