# Inspection of the text of rules version 8: interest

Branch `cc/v8-text`, commits `8836746e..0b46ff5a`, read on 30 December 2026 by an inspector who had not seen the work before. "Page" means the author's `FOR-INSPECTOR.md`. Requirement ids leave out the prefix `NC-GYM-CARD-`, and `INTEREST-…`, `LIFE-…` and the like leave out `RULES-` too.

## Verdict: MERGE

I found nothing in this text that has to change before it is merged. Two things outside it have to happen first or at the same time:

- **Version 7's text has to be repaired first.** This branch contains it, and its own inspection says DO NOT MERGE for one lost line: no requirement says when the term of an approval starts (`SETTLE-047` ends at version 6). The line that restores it must hold for "7 or higher", or version 8 lacks it again.
- **The numbers have to be moved when versions 6 and 8 meet** (section "What will collide").

## Blocking

None.

## Not blocking

**1. The proof design contradicts the world design about who may state parts and reversals.** `proof/proof-design.md`, line 154: "or those of parts and reversals, which it knows for version 7 only". At version 8 the manifest reader requires those lines (`WORLD-507`), and it knows a further group, the settings of interest, at version 8 alone (`WORLD-585`, `-586`). The sentence was changed by this branch in two other places and missed here. Known by reading. Change: "which it knows from version 7 on, or those of interest, which it knows from version 8 on".

**2. The need of returned payments is one sentence, and too thin to build on.** `rules/interest-design.md` §11 says only that a returned payment "was in the full-balance test". Whoever writes that area will need four more facts, and version 8 is where they are known: the payment lowered every day's addition from its crediting step on, so those days are owed again and no slot says which they were; interest may then run from the first day the balance was not covered, or only from the day of the return, and 1026.54(b)(2) allows the first without requiring it; the marks of a statement already cut, and its late fee, stay or are corrected; and `VI5` and `V2` count payments as they were credited. The other three needs (refunds with their three places, a second rate, disputes) are precise enough. Change: two or three sentences. Nothing of a later area would be written by it.

**3. The name of the balance method does not fit its own description.** Design §7 says the name would be "average daily balance (including new purchases)", 1026.60(g)(1)(i). The regulation defines that method by "dividing by the number of days in the billing cycle", and design §5 says that no average is ever formed. 1026.60(g)(4), "Daily balance", describes what the rules do: each day's beginning balance, plus new purchases, less payments and credits. Both give the same interest here. No name is printed, so nothing is wrong in an outcome. Change: name (g)(4), or say why (g)(1)(i) is preferred.

**4. Comment 53-4 is cited for more than it says.** Design §3 and §11 say that balances with one rate may be treated as one. The comment says so for an account on which at least one other balance has a *different* rate. For version 8, with one rate, nothing depends on it. It matters to whoever reads §11 for the second rate, where the condition is met. Change: add the condition.

**5. The sources of design §13 are not all in its table.** The design also uses 1026.10(a), 1026.11(a), 1026.13(d)(1) and (e)(1) and 1026.52(b)(2)(i)(A). They have no row and no grade. 1026.11 was never opened by the author. I opened it, and what the design says of it is right (see "Statements about sources").

**6. The table of planted images has no wrong flag on a statement.** `proof/proof-design.md` §18.4 lists sixteen images, and `PROOF-1404` turns them into the test that holds the Rust checker to the invariants. I switched off one condition of the author's invariants at a time. Of 16 conditions, 5 can be left out and all sixteen images are still judged as wanted: that bit 1 of `grace` is not set before a due day is closed; that `flags` stays below 4 and the first statement has no `NO_GRACE`; that `NO_GRACE` needs a statement that was tested; that it must be set when that statement was not paid; and `VI3` on a statement. A checker that forgot them would pass this test. Change: add two rows that I tried on the author's program, "E1, 3 Feb, slot 5 `flags` 2 for 0" and "E2, 20 Jan, slot 3 `grace` 2 for 0". Each is reported as VI2 and as nothing else. For `NO_GRACE` missing on a charged statement ("E5, 3 Feb, slot 6 `flags` 0 with slot 3 `grace` 0") VI1 and VI2 report together, so the row, or `PROOF-1404`, has to allow two names.

**7. Two sentences of the rules design still speak of interest as something to come.** `rules/rules-design.md` §14, row "Late fee in the minimum payment": "Interest can join in the same place"; row "Year-to-date total": "four of the eight bytes left for interest". Both are harmless, and both read oddly beside version 8. The paragraph on single payments ((b)(3), same file, §6.4) says for `R = 3` that a payment credited a step later can cost a late fee and that the clause therefore asks for its date. At version 8 it can also cost a day of interest. Design §7 refers to that list as the whole one.

**8. The text gives no bound for a year.** It says that the interest is less than one cent below the exact amount for each statement, which is right. For a year that is less than 12 cents, because at most 12 cycles close. In my streams, of 200 days at most, the most that truncation took from one account was 4.15 cents; over 200,000 made-up years of up to 12 charged statements it was 10.18. One clause in design §5 would answer the question every reader asks.

**9. One statement of the decision page is false for the first charged cycle.** `decisions/interest.md`, option 7: "An account that pays every minimum owes less each month". The minimum of the statement that ends a free cycle contains no interest, and the next cycle is then charged from its first day. My model, 200,000 cents at 24%, every minimum paid on the 20th: the statements are 200,000, 201,525, 199,284, 197,505. The debt rises once and falls after that. Change: "owes less each month once its statements carry the interest". The rule itself is right.

**10. No example has a statement that is paid but for its late fee.** The third fork says that the fee counts for grace. My misreading "an unpaid late fee does not cost grace" passes all 68 examples. Random streams show it (3 of 60, through VI2, VI3 and VI5), and so do 10 of the vectors, so a builder would be caught, but late and without an explanation. Change: E24 once more with a payment of 30,950 for 33,450. The next statement then has interest 629, a balance of 3,129 and `flags` 2.

**11. Small matters of wording.** `proof/proof-design.md`, line 952: "VL1 to VL5 for version 7 VP1 to VP8" lacks "and,". `engine/engine-design.md` line 618 explains for version 7 how the four layout functions answer and says nothing of 8; the answer is in §12.3.

## What I ran, with my numbers

**My own model**, an extension of the inspector's model of version 7. I wrote it from the text before I opened the author's models. The recount of `VI5` in it is a second program of mine, written from the paragraph *The recount* alone.

| Run | Result |
|---|---|
| The 68 worked examples, each also with a restart at every barrier | 68 of 68; 2,288 values, 0 differences; no invariant violated |
| 2,500 random streams of my own generator, seeds 100 to 2599, against both of the author's models | 707,452 records, 193,630 barriers, 10,840 statements, 2,546 of them with interest: 0 differences after every TICK and CHECKPOINT, and none in the texts of the statements. My recount and all other invariants hold at every barrier. Restarts at every barrier, and at three single ones, change nothing |
| The interest of each of those 10,840 statements against a sum of exact fractions | equal after rounding down, every time |
| 400 streams at a rate of 0, at versions 7 and 8 | equal but for the bytes that version 8 claims |
| The author's 110 vectors through my model | 110 of 110, 44,134 records: tables, egress, dead letters and hashes are equal, and no invariant is violated |

Among the 2,500 streams: 7,477 gaps in the TICKs, 3,898 of them ended by a TICK after midnight; 3,229 statements cut late; 1,662 statements on which grace is lost, 732 that fail again in a charged cycle, 717 paid in full in a charged cycle, 264 free after a regained one; 1,709 minimum payments decided by interest; 193 late fees capped by a minimum that contains interest; 145 or more payments each out of turn in time, out of turn too late, lost, one cent over, one second late.

**The author's commands**, run again in a copy:

| Command | Page | Mine |
|---|---|---|
| `interest_check.py examples` | 68 of 68, 2,336 values each | the same |
| `interest_check.py raised` | 1,853, 0 not noticed | the same |
| `interest_check.py planted` | 16 of 16 | the same |
| `interest_check.py vectors` | 110 vectors, 0 differences | the same |
| `interest_check.py compare 400 1000` | 500 streams, 0 differences, 194,081 records | the same, also 38,008 barriers, 2,112 statements, 399 with interest, 274 that lose grace, 102 that regain it |
| `interest_check.py misreadings 48` | 55 of 55, 7 silent | 55 of 55, and the same 7 |
| `interest_prose.py` | 105 equations; 427 raised, 0 not noticed | the same |
| `interest_world.py` | 14,886 records, 336 statements, 230 with interest | the same; all twelve floors occur, the rarest 8 times; busiest account 275 of 512 |
| `interest_world.py attacks` | kinds 69 to 72 | the same: of 8 images each, kinds 69 and 70 dead-letter the opening in all; kind 71 leaves the table equal to the base and breaks W23 in all; kind 72 (7 images) dead-letters nothing |
| `lines_check.py`, `sections_check.py` | 2,970 lines, 208 new; 265 references | the same |

**The lines, by a script of my own:** 208 new ids, each `[ ]`; none lost, none twice, no id cited that does not exist. 147 old lines changed, 75 of them `[x]`, and no marker changed. Each of the 147 is named on the page. The 75 changed `[x]` lines are lists of versions or an upper bound of 7. The specs files say that a version the program does not follow yet is not counted for the marker, so none of them claims something untested; that includes `WIRE-083`, which gained a clause about the rate. Every line that was given an upper bound of 7 has a counterpart for version 8.

**Errors of my own.** Three sets, none of them in the author's lists.

*27 misreadings planted in the author's second model*, run through his command `misreadings`:

- 23 are shown by a stream and by an example.
- One is no error at all: the second model works out open-to-buy again at the end of a step, so my change of it had no effect.
- "The product is formed in 64 bits" is shown by E45 and by none of 492 streams. Design §9 says so.
- "The rate is shown with one decimal" is shown by streams and by no example. `INTEREST-056` has the value 24.99% in the line itself, which is enough.
- "An unpaid late fee does not cost grace" is shown by streams and vectors and by no example (finding 10).

*24 errors in the pages.* The author's scripts noticed one, a wrong flag in a table of an example. They missed 23:

- in sentences of examples: "1 to 19 February" for "2 to", "five days before" for "four";
- in requirement lines: a value in the lists of `INTEREST-043` and `-055`, `z.due_day − z.cut_day` for `z.due_day + 1 − z.cut_day` in `INTEREST-032`, a digit in `TICK-048` and in `PROOF-1421`, the number of a draw concern;
- in the design documents and the decision page, among others: 3,954 for 3,945, 33,540 for 33,450, 2,500 for 25,000, a wrong example number, 820,000 for 802,000, 58 streams for 57, the offered rate 10,000 for 10,001, `3_660_000` for `3_650_000`.

The page does not claim otherwise: its prose check covers equations between backticks, tables and example numbers. But nobody should read "427 raised, 0 not noticed" as "the numbers in the pages are checked". I worked the numbers of the design's §5 and §6.5, both value lists (`model/lines_v8.py`) and the engine's constants by hand or with my model, and they are right.

*16 conditions of the invariants switched off one at a time:* 11 noticed, 5 not (finding 6).

**How independent are the author's two models?** For interest the page's claim holds. The first adds one day at a time, reads the marks after each day and divides once. The second keeps the day of an account's last event, adds balance times days, treats the one day that ends with the step by itself, and divides in two terms. The recount behind `VI5` is a third method, with no running sum. What lies beneath is shared or by the same hand: each stands on one of the two version 7 models, and they share the builder of records, the checksum, the reader of the examples, the generator and the judge, whose history is always taken from the first model. A misreading of the *text* by its author would be in both. My model was written from the text by somebody else and found none.

**Rust:** in a clone at `0b46ff5a`, under the machine lock, `cargo test -p nc-gym-card --lib --test proof-core --test proof-errors`: 826, 234 and 74 passed, 0 failed, 2 + 0 + 2 ignored, from 18:00:49 to 18:07:28. The kernel log shows no suspend in that time; the build before it spanned one. More runs are not needed for this branch: no `.rs` or `.toml` file differs from its base, and two tests alone read these documents, `tests/proof-errors.rs:164` and `tests/proof-core/versions.rs:606`. Both are in the run. The build output is removed. The page's list of Rust places that the builder has to change is right as far as I followed it. I add three that he should look at: `oracle/tests/payments_with_settlement.rs:326` (STATEMENT bytes 41 to 63 are zero), `oracle/src/plan.rs:49` (a message that lists the versions) and `oracle/src/state_tests.rs:850` and `:859`.

## The hard places

1. **Exactness.** Equal to exact fractions on every example and every statement of my streams. The text allows one order of operations only: `INTEREST-041` and `-042` fix one division for each statement, after the sum. I found no stream on which two orders that the text allows give two results.
2. **Parts and reversal.** Two parts in one cycle and in two, a part after the hold expired, a number used twice, a reversal after a part and a step after midnight that closes several days were all in the 2,500 streams. `INTEREST-020` to `-031` answer each of them. A reversal changes no sum.
3. **A restart.** The text says what a restart must bring back: `INTEREST-065` and design §8.2 name `interest_sum`, `grace`, `rate` and the last statement. What is *fresh* lives within one step and need not come back (`INTEREST-024`, `ENGINE-SETTLE-096`). My model, restarted from the bytes at every barrier, agrees.
4. **The late fee.** With interest in the minimum the cap rises: 3,784 in E25 against 2,825 without a rate. This follows 1026.52(b)(2)(i)(A), which caps the fee at the minimum payment that was due.
5. **The seven misreadings that pass every invariant** are named in design §9, and each is caught by an example. They are the right kinds, and design §9 is not a complete list of the wrong programs. The two that keep state in memory are complete as far as I can find: of my 19 misreadings of the money rules none passes the invariants over a stream except the 64-bit product, which §9 names (and the one that is no error). The five about the text are examples of a class: all eight misreadings of the text that I planted pass every invariant too, as they must, because no slot holds a text. §9 says this at its end ("only a comparison of texts finds them"). One more word there, "among others", would keep a reader from taking five for all.

## Where the text was silent or said a thing twice

Nowhere did the text leave my model a choice of outcome. Said twice, with one meaning: `PROOF-580` and `PROOF-1379` on the word `PAST_DUE`. The inherited `STMT-025` ("every clearing that the step posts" is counted) can still be read against `LIFE-078`; that is finding 2 of the inspection of version 7.

What the old inspection of the provisional text found is closed. Its three blocking findings: the recount is defined in a paragraph of its own, takes posting days from the ingress and judges every stream (`INTEREST-075`, `-078`); a statement without grace shows no date (`INTEREST-061`, E51); `WIRE-083` carries the condition on the rate. Its eleven smaller ones have a line or a sentence each. The conditions of the ruling are met: the lines have the facet `INTEREST`; E47 and E51 expose the planted misreading of `STMT-120`; interest uses the amount that a step added to `posted`, and E58 fails under both wrong readings.

## Statements about sources

Read by me as text at the eCFR, issue of 22 December 2026; the SHA-256 of all thirteen files equals the one in `card-year-design.md` §8.2.

- **Confirmed:** 1026.5(b)(2)(ii)(B)(1) and (3); 1026.6(b)(2); 1026.7(b)(4), (5), (6)(ii), (8) and (12); comments 7(b)(5)-4.i.C and 7(b)(6)-3; 1026.10(a); 1026.13(d)(1) and (e)(1) with their comments; 1026.14(a) and (b), comments 14(a)-4 and -6; 1026.52(b)(2)(i)(A); 1026.53(a), comment 53-1; 1026.54(a) and (b), comments 54(a)(1)-1 to -6; 1026.55(b)(2) and (3).
- **Narrower than cited:** comment 53-4 (finding 4). **A better fit exists:** 1026.60(g)(4) (finding 3).
- **1026.11, which the author did not open:** design §13.1 rests one statement on 1026.11(a), that a credit balance is refunded on request and after six months. The section says: on written request within seven business days, and a good-faith effort when the balance stays for more than six months. The statement is right, and no value rests on it.
- **1026.9, which the author did not open:** the text does not cite it. Open question 1 names 1026.55(b)(3), whose exception depends on a notice under 1026.9. Whoever takes up that question must read 1026.9 first.
- **Silent:** the regulation prescribes no method, no rounding and no condition for grace. The design calls these house rules, which is what they are.

## The forks

**1. No change into version 8 inside a run.** Follows the working ruling and is the cheaper choice to reverse: a later version adds a record that sets the rate of an open account. I reworked the page's case (E1 with a change on 15 January): `30,000 × 31` cent-days or 930 cents if the due day charges back to the cut, `30,000 × 18` or 540 if the sum begins with the change. The first charges 13 days that were promised free; the second is a cycle that no example describes. A builder could go wrong only by allowing `--apply-rules`, and two lines forbid it. A specialist will not object: a real issuer converts at a cycle boundary with a notice.

**2. A cycle that began charged stays charged after payment in full.** Allowed, in the regulation's own words. 1026.54(a) limits only charges "as a result of the loss of a grace period". Comment 54(a)(1)-2.ii.A is this case: the account is not eligible for grace on 31 March, the balance is paid in full on 25 April, and the issuer may charge both the old balance from 1 to 24 April and the new purchase from its date to the end of the cycle. 1026.54(b) concerns disputes and returned payments and does not touch it. My cases, 100,000 cents at 20% with only the minimum paid on the first statement and a further purchase of 40,000 on 25 February:

| Second statement of 99,156 paid in full on | Next statement's interest, version 8 | If grace covered new purchases from the day of payment | If no trailing interest were charged at all |
|---|---|---|---|
| 3 February | 185 | 54 | 0 |
| 12 February | 674 | 543 | 0 |
| 24 February, the due day | 1,326 | 1,195 | 0 |

A specialist will not object to the rule. He will object if the cardholder is not told, and the statement does say it (`INTEREST-061`). Reversing costs a second sum of eight bytes, which LEDGER does not have. This is the fork that is dearest to reverse.

**3. Grace needs the whole new balance, fee and interest included.** Allowed: comment 54(a)(1)-1 leaves the conditions to the issuer. Its worked example conditions grace on the *purchase balance* being paid in full, so version 8 is stricter than the example and inside the text. My case, a first statement on which only the minimum was paid, then a second one paid in full or paid but for the interest:

| Second statement: 99,156, of which 1,656 is interest | Third statement | A purchase of 40,000 on 5 March costs in the cycle to 1 April |
|---|---|---|
| paid in full, and the third too | 977 of interest, `flags` 0 | 0 |
| 97,500 paid, all but the interest, and the third in full | 987 of interest, `flags` 2 | 639, with the 2,643 of the third statement |

If only purchases counted, the second row would cost what the first does.

A specialist may ask whether anybody loses grace for a few cents of interest. Yes, by design, and for one cent (E4). A builder would get wrong which balance is meant; `INTEREST-032` names it.

**4. The year to date adds truncated amounts** (1,858 and not 1,859 in E67). Right: a statement may not show interest that nobody was charged. **5. The sum in cent-days** is one of the accepted forms (comment 7(b)(5)-4.i.C). A specialist will find the unit odd; a change is text only. **6. A statement cut so late that it is never tested keeps grace.** In the cardholder's favour, in line with the past-due mark, and impossible while the TICKs come. **7. Invented rates:** settings, nothing rests on them. **8. `matrix` and seeded kills from `release` on:** sound, since the aimed kills of E54 run at every scale.

I would take the author's side in all eight.

## What will collide

**With version 6** (`cc/v6-text` at `0228d4dd`, three commits past `11759274`), by my script. The trial merge and the reading of version 6 were done one commit earlier, at `792f11d5`; the last one changes two lines of the proof leaf and moves no number. Only identifiers that both branches *define* are counted.

| Facet | Version 6 defines | Version 8 defines | Both | If version 8 alone moves | If 6, 7 and 8 land in this order |
|---|---|---|---|---|---|
| `ENGINE-OPS` | 079 to 099 | 090 to 096 | 090 to 096 | 100 to 106 | 111 to 117 |
| `ENGINE-TICK` | 039 to 045 | 044 to 052 | 044, 045 | 053, 054 for these two | 051 to 059 |
| `ENGINE-SETTLE` | 089 to 092 | 095 to 097 | none | stay | 099 to 101 |
| `ENGINE-RUN` | 228 to 234 | 236 to 239 | none | stay | 243 to 246 |
| `WORLD` | 465 to 538 | 554 to 603 | none | stay | 623 to 672 |
| `PROOF` | 1318 to 1377 | 1374 to 1426 | 1374 to 1377 | 1427 to 1430 | 1434 to 1486 |
| World properties | W21 | W23 | none | stay | W24 |
| Mutation kinds | 54 to 64 | 69 to 72 | none | stay | 80 to 83 |
| Draw concerns | 14 to 16 | 17, 18 | none | stay | 19, 20 |
| Sections added | none at the end | engine §12, world §16, proof §18 | none | stay | stay |

The page's list of collisions is complete. The fifth column is the least work and is right if version 7 stays where it is and version 6 comes later. But versions 6 and 7 collide on far more: `OPS` 079 to 089, `TICK` 039 to 043, `SETTLE` 089 to 092, `RUN` 228 to 234, `WORLD` 465 to 538, `PROOF` 1318 to 1373, W21, kinds 54 to 64, concerns 14 and 15. If version 7 moves behind version 6 (`OPS` 100 to 110, `RUN` 235 to 242, `SETTLE` 093 to 098, `TICK` 046 to 050, `PROOF` 1378 to 1433, `WORLD` 539 to 622, W22 and W23, kinds 65 to 79, concerns 17 and 18), version 8 has to follow, and the last column holds. Three branches already stand on `0b46ff5a` (`cc/v11-text`, `cc/rate-text`, `cc/statement-text`), and every number that moves here moves for them. Three more stand on version 7 (`cc/openings-text`, `cc/v9-text`, `cc/v13-text`). Only two stand on version 6 (`cc/standin2-text`, `cc/year-change-text`), both without a commit of their own when I looked. **It is therefore cheaper to move version 6** behind the highest numbers of versions 7 and 8. Under the rule "the branch brought onto the line later moves" that means: land 7 and 8 first.

No byte collides. `rate`, `interest_sum`, `grace` and `NO_GRACE` are free on `cc/v6-text`, which takes AUTH `32..39`, bit 2 of `legs`, record kind 7, response codes 6 and 7, and record bytes 80 to 83 of two legs. What had to be left free is free: APPROVAL `32..48` and byte 51, LEDGER `28..32`, `60..64` and bits 2 to 7 of byte 57, bits 2 to 7 of STATEMENT `flags`.

A trial merge of the two branches conflicts in ten files. 101 lines that version 6 changes are changed by 7 or 8 as well, 87 of them by 8.

**What becomes untrue in version 8's text once version 6 exists.**

*Lists of versions.* 110 requirement lines and 49 lines of the design documents name version 8 beside 7 and leave out 6, for example "5, 7 or 8". 31 of the 110 say only "7 or 8" and stay true unless they are in the next list. A search for "7 and 8", "7 or 8" and "neither 7 nor 8" finds all of them. "7 or lower" stays right.

*Lines whose content changes, not only a list:*

- `INTEREST-013` and `ENGINE-RUN-237`: "every other byte of an AUTH slot as `LIMIT-012`", and `32..40` as a reserved range. AUTH `32..39` is stand-in's; the reference must be `STANDIN-026`, and the reserved range is byte 39 alone.
- `INTEREST-068` (V13): "32 to 39 of every AUTH slot" must be 39.
- `INTEREST-012`, through `LIFE-070`: an `AUTH_DECIDE` also writes AUTH bytes 32 to 38, and an `ADVICE` writes byte 0 of an approval.
- `INTEREST-039` and `ENGINE-TICK-045`, through `LIMIT-042` and `TICK-024`: a step that closes a day also writes AUTH 32 to 35 and 38.
- `INTEREST-001`, through `LIFE-040`: the four parameters of stand-in belong to the range. Design §1 ("adds no run parameter") stays true.
- `INTEREST-077`: the checker also evaluates the invariants of stand-in.
- `INTEREST-018` and the bounds of design §5 stay true: the network's approvals post through the same clearings.
- `LIFE-051` and `LIFE-056` in their form of this branch ("7 or 8"): record kind 7 is dead-lettered, and bit 2 of `legs` is kept zero. Both are false with version 6.
- `ENGINE-RUN-234`: "`None` for code 7 at every version from 1 to 8". `WORLD` lines on the known kinds, on `unknown_kind` and on W9 need `ADVICE` as well.
- `ENGINE-RUN-236`, `OPS-091`, `WORLD-567`, `-590`, `-595`: true as comparisons of 8 with 7 if both contain 6.

*Sentences:*

- `rules-design.md` §1: "No rules have the number 6, which is held for stand-in".
- `interest-design.md`, header "Stands on": stand-in is missing. §11, row "Stand-in", stays true.
- `engine-design.md` §11.4 and §12.3 on the kinds, and `R` "for all seven" versions in `engine-specs.md`, which become eight.
- `world-design.md`: "Seven rules versions"; §16.2 "The number 16 is left free"; §16.3 on the lines of a manifest, which gain those of version 6; §16.5 "the 68 kinds of version 7".
- `proof-design.md` §18.3: the manifest of an interest case states the default settings "for limits, parts and interest", and must state those of stand-in.
- `vectors.json` and the digests: version 6 raises `AUTH.network_next` with every request, so the final table and its SHA-256 change in every version 8 vector that has a request. `INTEREST-003` and E44 compare 7 with 8 and stay true.
- The page: the refusals of `R = 6` go.

## Not verified

- No line of version 8 was tested against a Rust program, because none exists. I did not generate `interest` with a Rust generator, and the digests of the new sets are not computed.
- The floors of `hostile-interest` (`PROOF-1386`) and of the kills (`PROOF-1391`), and all run times.
- The 208 new lines against a builder's eye for how long they take to test; and `lines_check.py` calls four of them weakly worded (`TICK-045`, `PROOF-1386`, `INTEREST-005`, `-060`), which I read and found clear.
- In the second half of my errors in the pages (from the 16th on) I ran `interest_prose.py` alone, because `interest_check.py examples` reads only the examples file.
- `cc/v7-text` still stood at `8836746e` when I finished, so the repair of version 7 was not there to be read against version 8.
- `git merge-tree`, which I used to count the merge conflicts, writes unreferenced objects into the object store that all worktrees share. No branch, file or index was changed.
- No script holds a requirement line to a model. I compared the 82 lines of the rules leaf with my model by reading, and read the 126 others for sense and contradiction.
