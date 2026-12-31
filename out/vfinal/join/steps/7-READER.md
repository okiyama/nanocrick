**The step holds.** Nothing has to change before the next step stands on it. Findings 1 and 2 should be settled before anyone builds version 7; findings 3 to 6 are single sentences.

# Fresh reading of step 7: clearing in parts and reversal, on the line with stand-in

Read at commit `adcabfd2` of `cc/line`, against `d176f22a` (the line before) and `de7851bc` (the text of version 7). At 21:07 on 30 December, while I was reading, the shared worktree moved on to `2734a70b`, the join of version 8. From then on I used my own clone at `adcabfd2`. Where I looked at `2734a70b`, I say so.

**Words.** *Version 6*, "stand-in": when the card issuer answers too late, the network approves the purchase for it and tells it afterwards by an *advice*. *Version 7*: a purchase can be cleared (charged) in several *parts*, and a merchant can take back all or some of an approval by a *reversal*. A *flag* is a mark on an approval: 1 `NO_APPROVAL`, charged before the issuer knew of an approval; 2 `OVER_CLEARED`, charged for more than was approved; 4 `AFTER_END`, charged after the approval had ended. They add up, so 5 is 1 and 4. A *set* is a named list of settings for the stream generator, and its *floor* is the list of situations that the set must contain. Amounts are in cents.

**How I know** is given with each finding: *read*, *by hand* or *by script*.

## Findings, by weight

### 1. No test stream has a network approval that is then cleared in parts or taken back, except the two examples

**Where:** `WORLD-591` (the set `parts`), `world-design.md` §15.1, `proof-design.md` §17.2 and §17.5.

**What is wrong.** In `parts` every issuer answers in time. The documents say so openly. Two consequences are not spelled out:

- *Five wrong programs that a builder could plausibly write pass everything generated for version 7, and P24 and B19 too* (next table).
- *`PROOF-1507` has no stream for its new half.* That line says which flags the checker accepts on a network approval at version 7. The checker asks for it only on a stream whose manifest says "well-formed". P24 and B19 are of kind "edited", so the check is skipped there, and `parts` has no network approval. A checker that wrongly reports flags 1 or 5 would never be found out. The same holds for the exception in `WORLD-612`.

This matters outside the suites: at the default settings of version 7 issuers do fall silent, so an ordinary `run --rules-version 7` can meet these cases.

| | Wrong program | What it does to a cardholder | P24, B19 | 60 streams, all answers in time | 60 streams with silent issuers |
|---|---|---|---|---|---|
| A | Asks "did the network approve this?" instead of "is the advice still missing?", so the first part ends every network approval, also one advised long ago | the hold for the rest is lost and the credit is lent twice | not seen | not seen | seen in 59 |
| B | Posts a part before it looks at an advice that came in the same hour | flag 1 without reason, the hold is lost | not seen | not seen | seen in 9 |
| C | A reversal that waited for the advice ends the approval whatever its amount | 100 of 300 taken back releases all 300 | not seen | not seen | seen in 14 |
| D | Counts the term of a network approval from the request, not from the step that took the advice | the hold ends days too early | not seen | not seen | seen in 60 |
| E | Gives the network its count of the day back when a part is posted before the advice | the network lends beyond its daily limit | not seen | not seen | 0 of 60; seen in 60 of 60 further streams with three late requests a day |

*By script:* each fault planted in my own model of the settlement rules (scratch, `five.py`, `five_e.py`). P24 and B19 were compared at every hour, the streams at midnight. B19 misses C because it takes back the whole amount. P24 misses E because its part comes on the next day. I did not run the project's own invariant checker on them. The version 6 suites would catch A to D only where a program shares that code between the versions.

**Smallest change:** one more set in the world leaf, for example `standin-parts`: `standin` with `rules_version = 7`, `split_permille = 400`, `split_open_permille = 250` and `reversal_permille = 200`, run by the suites `oracle` and `invariants`. Its floor:

1. a network approval, advised before its first part, that at least two steps post to and that has no flag (A);
2. one whose advice and first part are taken by one step and that stays open (B);
3. one with a partial reversal before the advice, whose hold afterwards is the rest (C);
4. one that expires with something posted and no flag (D);
5. a part posted before the advice on the day of the request, and a later request that day which the network refuses for its daily sum or number (E);
6. one that ends with flag 1 and one that ends with 5 (`PROOF-1507`).

Whether these values reach the floor needs the generator, which I did not run. If the set is not wanted now, `proof-design.md` §17.5 should say that `PROOF-1507` is tested by no stream.

### 2. The two examples of the ruled cases are checked by no program in the tree

**Where:** `parts_examples.py`, function `alone()`; `approval-parts-examples.md`, P24 and B19.

**What is wrong.** `parts_check.py examples` reports 47 of 47 and then names P24 and B19 as not played, because its models have no stand-in. The page says this. What it does not say: I raised each number in the result tables of the two by one, and `parts_prose.py`, the only landed check that still reads them, missed **140 of 149** (P24 74 of 79, B19 66 of 70). For the other examples the count is 0 of 1,558.

**The values themselves are right.** I worked both by hand, my own model gives the same, and so did the joining agent's scratch model. The risk is a later edit.

**Smallest change:** land the scratch composition (`join/joint/joint.py`, about 25 lines), so that `parts_check.py` can play the two. It lies in a temporary folder and is lost at a restart. My model and that composition agree on 50 random streams with stand-in, parts and reversals, compared after every hour: 0 differences.

### 3. A sentence on well-formed streams excludes example B19

**Where:** `approval-parts-design.md` §10, second bullet: "Nothing follows one that leaves nothing to claim."

**What is wrong.** Since version 6 lies below, the advice does follow a full reversal. It does so in B19, and the generator writes such streams (`WORLD-601` with `WORLD-482`). *Read.* The checks W21 and W24 say it correctly.

**Smallest change:** "No part and no further reversal follows one that leaves nothing to claim." The sentence is unchanged at `2734a70b`.

### 4. A purchase that was cancelled and then charged can look harmless

**Where:** `approval-parts-design.md` §9 (what no check can see) and §11, row *Disputes*; the rule is `LIFE-091`.

**What is wrong.** A merchant takes back all of 30,000 and later charges 12,000. If the issuer had approved, the approval ends with flags 6: over-cleared, after the end. If the network had approved and the advice was still missing, it ends with flag 1 alone, the mark of any purchase whose advice came late. The rules are clear and consistent here, but §9 says without exception that `OVER_CLEARED` marks what is posted beyond the approval. *By hand, and by my model.* No well-formed stream has the case.

**Smallest change:** one sentence in §9: "Beside `NO_APPROVAL` it is not set, so a purchase that was taken back before the advice and then charged has `NO_APPROVAL` alone; `reversed_amount` shows it." The row *Disputes* should name `NO_APPROVAL` too.

### 5. "Open: approved, holding `request_amount`" is no longer true of every version

**Where:** `rules-design.md` §4.6, table of states. At version 7 an open approval holds what is left. The paragraph below the table sends the reader on for the meaning of `hold`, so nobody is misled for long. *Read.* **Smallest change:** "holding `request_amount`, in version 7 what is left of it".

### 6. Small points about the page, not about the text

- Five changed lines are not named on the page: `ENGINE-RUN-036`, `-144`, `-145`, `-146`, `-148`. Each only lets a list of versions include 6 and 7. They are right, and the page's general sentence covers them.
- `joined_check.py` shows me 24 lists to read, the page says 25. The page also says that one was corrected after the count, which would explain it. The 7 sentences and "no errors" agree.
- `ENGINE-TICK-045` (without a network approval, version 6 settles as version 5) now ends at 6 and has no counterpart for 7. Nothing is lost: `LIFE-039` compares versions 6 and 7.
- `ID-PLAN.md` names `0b46ff5a` as the head of version 8, `id-plan.json` names `01e71e5e`.

## Point by point

### 1. Mechanics (by script)

| Question | Result |
|---|---|
| Lines | 2,912 before, 2,763 in the text of version 7, 3,165 on the line. No id twice |
| Is every line of both parents there? | yes. Only three are new: `RULES-LIFE-118`, `RULES-LIFE-119`, `PROOF-1507` |
| Renumbering | I renumbered `de7851bc` by the plan myself: same ids and marks as the project's renumbered commit, and same texts. 441 numbers changed, as the page says |
| Marks `[x]` and `[ ]` | none differs from the line before. Against version 7 one does, `PROOF-397`, which version 6 had changed |
| Old numbers | `joined_check.py`: no citation of a line that does not exist |
| `ENGINE-RUN-274` | cited once, in `engine-design.md` §11 ("The program runs the versions 1 to 7"), which fits the new content. `ENGINE-RUN-231`, its number before the join, is another line on the line and is cited for that one |
| Changes of version 7 to older lines that were dropped | eight, all meant: `LIFE-027`, `-034`, `-037`, `LIMIT-048`, `WIRE-040`, `-082`, `INV-008`, `WORLD-059` |

**The sample of "5 becomes 6".** My pattern (a 5 replaced by a 6 inside a changed sentence) finds 56 sentences in the documents, fewer than the 60 asked for, so I read all 56. All are right. The one that carries most is `LIFE-039`: without reversals and with single final clearings, version 7 equals version 6 but for two marks. *By script:* 380 of the stand-in author's own random streams, run at 6 and at 7, with 1,798 network approvals, 475 of them cleared before the advice: 0 other differences.

**Lines whose words differ from both parents: 203.** Every one is on the page or in its annexes, but for the five in finding 6. I read each once with its word differences and found none wrong.

- ENGINE-OPS (6): 021 096 112 113 118 119
- ENGINE-TICK (3): 039 045 064
- ENGINE-SETTLE (1): 090
- ENGINE-RUN (11): 036 144 145 146 148 229 232 273 274 277 278
- RULES-WIRE (2): 013 124
- RULES-INV (1): 013
- RULES-SWITCH (1): 054
- RULES-STANDIN (11): 016 017 018 027 057 065 066 079 081 085 086
- RULES-LIFE (13): 039 040 051 055 056 070 099 101 105 112 113 118 119
- PROOF (24): 575 577 597 646 666 1194 1197 1345 1354 1376 1407 1453 1456 1457 1460 1475 1478 1479 1480 1483 1485 1495 1496 1507
- WORLD (130): 005 056 060 061 062 063 085 088 091 109 113 121 127 128 132 150 164 191 194 216 223 225 243 244 273 276 278 279 280 281 282 283 284 285 286 287 289 303 304 305 312 313 325 344 345 346 358 359 360 361 364 374 375 376 377 381 382 383 384 385 386 388 389 394 409 410 411 412 423 424 425 426 427 429 437 438 439 445 447 469 470 471 477 478 479 480 481 482 483 484 485 486 487 488 497 498 499 500 501 503 505 512 513 514 515 518 519 522 531 538 591 592 594 599 608 611 612 613 614 616 629 630 637 638 639 640 641 648 651 674

### 2. The two ruled cases and their neighbours

I worked P24 and B19 by hand from the requirement lines. **This was not blind:** their stated values were on the same screen as their inputs. All values agree. In P24 the account ends at 50,000 − 30,000 − 38,000 = −18,000. In B19 the second request is refused because 30,000 + 25,000 is above 50,000.

For the neighbours the purchase is 30,000, approved by the network. I reasoned them from the lines and then ran them through my model.

| Case | What happens | Lines |
|---|---|---|
| A final part of 30,000 overtakes the advice | cleared, flag 1, nothing held. The advice sets its bit only | `LIFE-080`, `-118`, `STANDIN-066` |
| Two parts before the advice, two steps | the first ends the approval (flag 1), the second adds 4: flags 5, counted as two purchases | `LIFE-080`, `-082`, `-078` |
| The same in one step | flag 1, counted as one purchase | `LIFE-078`, `-080` |
| Part and advice in one step | the advice counts first: open, 18,000 held after a part of 12,000, no flag | `LIFE-072`, `-074`, `-085` |
| "The issuer, answering late, refused" | cannot be said in the records: an answer after the timer has no effect, so the network's approval stands. Where the *network* refused, a part is posted and gets flag 1, and an advice does nothing | `LIFE-081`, `STANDIN-063`, `-066` |
| Part of it taken back (10,000), then a final part of 20,000, then the advice | cleared, flag 1, nothing held | `LIFE-080`, `-118` |
| All taken back, then a part | posted in full, flag 1 alone (finding 4) | `LIFE-075`, `-080`, `-091` |
| The advice names another amount after a part | no effect; without a part the hold is that of the request | `STANDIN-055`, `-059`, `-066` |
| The advice never comes, a part did | ended at the part. A later part is posted at any time, flags 5 | `LIFE-082`, `-118` |
| The advice never comes, a reversal did | waits to the end of the year and holds nothing. No term runs, so none can end | `STANDIN-062`, `LIFE-119` |
| The advice comes days late | the term of 7 days begins with that step (advice on 5 January 12:20, end on 13 January 00:00). A part does not renew it | `STANDIN-061`, `LIFE-086` |

Nothing is undefined. Three things are said twice, each time the same: `LIFE-118` with `LIFE-080` and `STANDIN-066`; `LIFE-119` with `STANDIN-062`; `LIFE-074` and `-117` with `STANDIN-059` to `-061`.

### 3. Lines that are true alone and false together

**I found no contradiction between two requirement lines.** Findings 3 to 5 are sentences of the designs. What I looked at:

- **The network's count of the day** (`STANDIN-068`, `-069`, `-074`, `-076`, `-078`; `LIFE-071`, `-119`): neither a part nor a reversal changes it. Giving it back in B19 would break invariant VS4.
- **`holds_window` and the log of requests** (`LIFE-070`, `-071`): a part changes no byte of the account's request slot.
- **`NO_APPROVAL`**: the same meaning in both texts; finding 4 is about what it hides.
- **Reconciliation** (`recon_breaks`): not affected by parts or reversals. A counter `standin_breaks` exists nowhere in the documents or the code.
- **Term of a hold**: `STANDIN-061` and `LIFE-117` name the same step.
- **Which approvals the program must visit** (`ENGINE-SETTLE-090`, `-091`, `-112`, `-113`): consistent. One that waits for its advice is not visited for a reversal, and is visited when the advice or a part comes.
- **Invariants on P24 and B19**, by reading: V8 to V11, V16 to V18, V27, V28, VP1 to VP3, VP7, VP8 and VS1 to VS6 hold. The others I did not go through one by one on these two examples.
- **The second table of `stand-in-specs.md`**, all 11 rows, pair by pair: each counterpart says the same but for the change of version 7. In the row of `STANDIN-065` the full posting itself is in `LIFE-075`; naming it there would complete the row.

### 4. What the streams do not reach

Finding 1.

### 5. The flags of a well-formed stream

`LIFE-112`, `WORLD-612` and `PROOF-1507` agree: no flag on an approval by the issuer; 0, 1 or 5 on one by the network. `PROOF-1507` is worded by what is forbidden and does not mention bits 3 to 7; `LIFE-008` keeps those at zero. *By script:* 400 streams that I made by the rules of `world-design.md` §15.2 (about 40 of 100 requests late) ended with 0, 1 and 5 on network approvals, 0 on the others, and nothing else. 4 alone would need an advised approval to end before its last message. It cannot, because its term starts with the advice or later, and the last message is timed by the earlier request.

### 6. The year that changes its version

Answered, and rightly. `year-change-design.md` §3 offers only 4 to 5 and 5 to 6.

| Pair | Answer | By its own conditions |
|---|---|---|
| 6 to 7 | no ("to a version above 6", until that version's text offers it; version 7's text says that none is defined) | right. The new field `parts` would be 0 on a purchase that was charged already, which says "no part was charged", and a repeat would be charged again (condition 3). `decisions/year-change.md` gives this reason |
| 5 to 7, 4 to 7 | no, for the same row and for "any other pair that leaves out a version" | right. Now that 7 stands on 6, both leave out a version |

`ENGINE-RUN-275`, `-276`, `PROOF-1458`, `engine-design.md` §11.5, `proof-design.md` §17.1 and `world-design.md` §4.10 say the same.

### 7. The authors' checks, run again on a clone at `adcabfd2`

| Check | Result | Page |
|---|---|---|
| `standin_docs.py` lines, facts, planted | ok; 428 places, 1,140 numbers; 0 of 1,140 unnoticed | same |
| `standin_check.py` examples, vectors | 72 of 72, 2,006 values, both models; 100 vectors, 0 differences | same |
| `change_docs.py` lines, facts | ok; 133 places, 325 numbers | same |
| `change_check.py` examples | 33 of 33, 1,161 values, both models | same |
| `parts_check.py` examples, vectors | 47 of 47, 2,927 values, both models; 170 vectors, 0 differences | same |
| `parts_check.py` raised, planted | 0 of 1,558 unnoticed; every planted fault reported as its own | same |
| `parts_prose.py` | all eleven parts right; 0 of 693 unnoticed | same |
| `joined_check.py` | no errors; 24 lists, 7 sentences | 25 lists |

**What they no longer check after the repairs** (read, from the differences of the scripts):

- `standin_docs.py`: that "`R` is 6" stands nowhere else in the stand-in specs (the page says so). For the lines that end at 6 it asks that the counterpart exists and speaks of 7, not that it says the same. The number of mutation kinds and the highest version are now read from the documents themselves, so a mistake made alike in two places passes.
- `parts_check.py`: P24, B19 and the row for version 6 of example X4. Its 170 vectors leave the network's request number at 0, where a right version 7 table counts up. Their heading says so; they must not be used unchanged on a joined model.
- `parts_prose.py`: nothing less than before. It learned the fields of stand-in.
- `change_docs.py`: unchanged. `change_outcomes.txt` differs from the line before in one line, `PROOF-1407`.

### 8. What step 8 meets

Interest is charged on what is posted, from the day of posting. **I found no place where stand-in makes that wrong:** an approval by the network, an advice and a late answer change no balance, no due test looks at them, and a part before the advice is posted by the step that ends its window. Interest's recount from the records relies on that last point. It is one more reason for the ruling in `LIFE-118`: if a part waited for its advice, the recount would be wrong.

In the text at `01e71e5e` three places did not know of stand-in. All three are settled in the join at `2734a70b`, which I looked at for these alone:

1. `INTEREST-013` laid out the account slot as version 5 does, with the network's counters as free bytes. It now follows `STANDIN-026`.
2. `INTEREST-012` did not name stand-in among the lines that may write.
3. The design did not say that a purchase the network approved above the credit limit is charged interest in full. It does now.

One thing carries over: the new set `interest` has no late answer either, so finding 1 holds for version 8 as well.

## What I did not verify

- I ran no Rust, none of the authors' stream comparisons and no `misreadings`, as told.
- Whether the settings in finding 1 reach their floor.
- The five wrong programs against the project's own invariant checker.
- The reasons in the page's annexes for `rules/` and `world/`. I read the changed requirement lines themselves, not the helper's reason for each.
- The changed sentences of the designs one by one. I read both rules designs, world §2.8, §4.8, §7 and §15, engine §11, proof §17 and the year-change texts in full, and the differences of the remaining engine and proof sections, some of them cut off at about 1,000 characters.
- The wording of the card network's rules, on which the choice between the two rulings rests, and what a real issuer does (open question 4 in §15 of the design).
- Version 8 beyond the places named above.

My scripts are in `/tmp/claude-1000/s/932045526554/scratchpad/reader-7/`: `mech.py`, `num.py`, `acc.py`, `s60.py`, `mine.py`, `five.py`, `five_e.py`, `p24.py`, `cmp.py`, `cmp2.py`.
