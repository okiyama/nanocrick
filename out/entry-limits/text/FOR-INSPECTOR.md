# Rules version 20, limits by entry method and giving back to a virtual card: for the inspector

Branch `cc/entry-text`, base `cc/v12-text` at `ace46660`, not pushed. The first round ended at `b757be3c`; the section "Fix round" at the end has the head of today and **replaces every count and claim above it that differs**. Worktree `/home/julian/Projects/nanocrick-entry-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/entry-limits/`. Source: `decisions/entry-limits.md` on `cc/sk-entry-limits` at `05fed9db`.

Read in this order: `rules/entry-limits-design.md`; `rules/entry-limits-examples.md` (E01 to E08, E13, E19 to E28, E32); `rules/entry-limits-specs.md`; `decisions/entry-limits.md`; `rules/entry-limits-waiting-examples.md`; then engine §13, world §17, proof §19.

## Where the text differs from the rulings page and the source: please decide

1. **4,600 dollars in a year, not 5,200.** The page takes 52 holds of 7 days. A hold ends in a step at midnight, and the next approval is confirmed after that midnight, so from the second on each takes 8 days: 46 approvals in 366 days. **This holds only for a merchant who charges no more than was approved**; without that condition there is no bound (1,600 dollars in an hour on a card of 100). With 30 days 12, as the source has it. The upper bound with no time lost would be 53. Design §5.3 has the arithmetic; `entry_check.py year` plays it.
2. **A virtual card never capped charges.** The page calls the price "a card limited to 100 dollars can be charged up to 5,200". One charge above its approval is posted in full in every version. What this version gives up is the cap on the sum of the approvals, and the text says that.
3. **With version 7 the figure is no bound.** A merchant who reverses and later charges need not wait for a hold to end. Only `N`, the points and credit are left. The waiting examples have the case.
4. **A charge before the record leg prevents the mark** (new). As the source has it, a merchant who charges first and asks afterwards would get his amount back at once, every time. The price is E24, second account: 30 of 100 dollars stay used up when decision, lower charge and record leg meet in that order in one window.
5. **An upper stop at 99,999,999** (new). Contradicting legs could otherwise lift the amount left far above any card's limit.
6. **An account whose card was never issued does not move** (new). Otherwise a card issued later would start with less than its limit.
7. **No switch "giving back: on".** The source lists it as a parameter. It is a rule of the version.
8. **With stand-in the bound is 25,499.90 dollars in a cycle**: 9,999.90 by points and 500 a day on up to 31 days. Across a close it is 19,999.80 within minutes by points alone, and 20,999.80 with stand-in's 500 on each side of midnight. The page has only "below 10,000".

## What was run

Python 3 in the worktree, 30 December, after the last suspend of the machine (15:12). Results are of the committed files unless a row says otherwise.

| Command (in `gym/card-year/third-model/entry-limits/`) | Result |
|---|---|
| `entry_check.py examples` | both models equal the hand-worked values on 35 of 35 examples, 1,309 values each |
| `entry_check.py raised` | 461 numbers and words of the results changed and 335 rows deleted, one at a time: 0 not noticed |
| `entry_check.py compare 200 N`, N = 0, 200 | 400 streams, 81,056 records, a restart at every barrier in both models (18,656 restarts): 0 differences, 0 violations. 1,993 requests got 11. 390 streams give the same tables at 12 and 20 with the limits off, and as many with nothing claimed in time |
| `entry_check.py misreadings 60`, in two parts | 56 misreadings. **Not one run of the committed files:** it was made before the streams for the two stops were added (seeds 14, 34 and 54 of the 60 differ) and before E15 was extended. It missed four; run again with the committed files, each of the four shows on a stream and breaks an example |
| `entry_check.py mutants` | 56 rows; 21 marked as missed by the invariants |
| `entry_check.py planted` | 9 images, each gives the invariant wanted and no other |
| `entry_check.py bound`, `year` | 999,990; 1,999,980; 2,549,990 cents. 46, 12 and 184 approvals with holds of 7, 30 and 1 days |
| `entry_check.py write 100`, `vectors` | 100 vectors with 13,480 records, 0 differences |
| `entry_waiting.py`, `raised` | 11 examples against version 7, 149 values, 0 differ; each raised by one: 0 not noticed. One program, not two |
| `entry_world.py` | `limited`: 4,125 records, 1,682 requests, 198 by thieves, 192 with code 11; every line of the floor is met. With no theft, limit or virtual card the stream is that of version 12; `credentialed` is unchanged. Kinds 85 to 90: 8 targets each, no dead letter, another table every time |
| `entry_docs.py lines` | 3,329 lines, 155 of version 20: ids unique, every cited id exists, every new id cited by a design document, all `[ ]`, no network named in a specs file; 29 lines end at version 19 and say so |
| `entry_docs.py changed ace46660` | all 3,174 old lines are there with their marker; 147 have another wording |
| `entry_docs.py facts`, `planted` | 232 numbers and names at 137 places, worked out from code and runs, agree; changed one at a time: 0 not noticed |
| `entry_docs.py mutants` | the 56 rows of proof §19.6 are what a second run gives |
| `tokens_docs.py`, `front_docs.py`, `standin_docs.py`: `lines`, `facts` | ok, after two of my sentences and one pattern in each of the first two were mended |
| `tokens_check.py`, `front_check.py`, `standin_check.py`: `examples` | 40 of 40, 31 of 31, 66 of 66 |
| `shared_edits.py` replayed into an empty copy | equals the branch |

**Rust: not run**, as the brief says. No `.rs`, `.toml`, `README.md`, `RESULTS.md` or `BREAKS.md` differs from the base. By search, two tests read a document I changed: `tests/proof-errors.rs:164` (the table of defective subjects in proof §6.6, which is byte for byte that of the base) and `tests/proof-core/versions.rs:606` (world lines that name the scale `release`; none of them is in my diff). Please run `proof-core` and `proof-errors`.

## Claims to check

1. **The bound**, design §3: 999,990 cents between two closes for claimed approvals in time, in every stream. It rests on VE1 with VE3, on the request number (E08), and on byte `39` being in the image (E18).
2. **The lock-out**: see "Fix round". One request without a proof no longer ends an account; one for every sixteen numbers left does.
3. **One order of the tests**, design §4: route 4, token 9, card number 9, open 3, presentation 8, request limit 5, entry test 11, controls 10, funds 2. E13 has code and points for every pair. An overtaken number and used-up points cannot be told apart from any slot.
4. **The network needs not know a repeat.** Every accepted `AUTH_DECIDE`, routed or not, raises `network_next`, so a repeat is always below it. One out of reach (HR-E12) is dropped and raises nothing; its repeat is out of reach as well, or a first request by then.
5. **Confirming moves nothing**; every other change of use does, as one sum for each approval (E19 to E22, E31).
6. **Contradicting legs** give 150 or 189 on a card of 100 (E27). Defined, not closed.
7. **Versions 12 and 20 agree** byte for byte without a virtual card number when no limit is set, or when everything in time is proven or refused. A virtual card number ends the equality, since the mark is written.
8. **No mask, kind or payload field is new.** Byte `39` is inside `32..40` of `card.network`. A third value of `op_scratch[1]`, 7, says "in time, refused by the entry test".
9. **A copied chip is not detected**: one place, design §9.

## What no check sees

First round, before VE7 to VE9: design §9. Beside it, 18 of the 56 misreadings pass every invariant, over the examples and over the first 8 streams that show them. Design §8 names them: another order of the tests, points for the wrong request, limits that are too strict, and a passed number that is let through. Proof §19.6 marks 21 rows as missed: over the example that the row names the checker says nothing. Five of these 21 it does notice on some stream, and two of the 18 are shown by the table E13 alone and so have no mark.

## What outside reading changed

Read as text: Transaction Processing Rules, 9 June 2026 (in part); Security Rules and Procedures, 4 August 2026 (in part); a fact sheet on smallest and largest amounts, February 2015; 12 CFR 1026.12(b) with comments 12(b)(2)(iii)-1 to -3. Design §12 has the places. No PDF and no extract is in git.

| Statement | Result |
|---|---|
| An issuer's ceiling, count or sum by entry method | **in no text**. All five values are house rules, and each place that shows them says so |
| Late requests stay outside, because a US credit programme may not go below the network's defaults | **in the text** (2.2.2, US part); the defaults themselves were not opened |
| The approved amount is zero after its term | **in the text** (2.8). That the late charge can be sent back is **not**: the chargeback guide was not opened, and the text claims nothing |
| Floor limits | the word is not in the processing rules |

## Numbers taken

`RULES-ENTRY` 001 to 064; `ENGINE-OPS` 140 to 150; `ENGINE-TICK` 049; `ENGINE-SETTLE` 095 to 098; `ENGINE-RUN` 245 to 249; `WORLD` 645 to 679; `PROOF` 1480 to 1527. Draw concerns 22 and 23, mutation kinds 85 to 90, set `limited`, defective subject D40, claim E1, house rules HR-E1 to HR-E12. From the allotment: version 20, response code 11, AUTH `39`, bit 7 of APPROVAL byte `1`, VE1 to VE9. `vfinal/ALLOCATION.md` has no entry for that bit and should get one. AUTH `39` and the bit were free on the base. AUTH `46..48` and payload `22..24` are untouched.

**Meeting the neighbours.** Ids overlap, as between all texts written side by side. Highest on the branches today: `cc/v8-text` TICK 052, SETTLE 097; `cc/v9-text` and `cc/v13-text` SETTLE 100; `cc/v11-text` TICK 058, SETTLE 099, RUN 246; `cc/v14-text` RUN 251, SETTLE 106, TICK 052, PROOF 1485, WORLD 696. Mutation kinds, draw concerns and defective subjects have to be looked at as well.

## Lines bounded or widened

147 existing requirement lines have another wording; no marker changed. Each with id, before and after: `changed-lines.md` in this folder. Two sorts:

- **Lists of versions** that ended with 12 name 20 as well ("10, 12 or 20"). Lines that hold at version 12 alone were left.
- **Lines that end at version 19**, 29 of them, each with a counterpart: `STANDIN-052`; `FRONT-040`, `-046`, `-048`; `TOKEN-011`, `-023`, `-037`, `-038`, `-047`, `-053`, `-057`, `-059` to `-063`, `-066`, `-068`, `-071`, `-073`, `-077`; `OPS-109`, `-112`, `-129`, `-130`, `-131`; `TICK-042`, `-047`; `PROOF-1470`. `INV-013` gets an exception for byte 39.

**61 of the 147 are `[x]`, and they name a version that no code has.** All 61 changed in a list of versions or of sections and in nothing else. I kept the marker, as versions 10 and 12 did with the same lines; read strictly, each is built only for the versions that the code knows (1 to 4 on this tree). If you read the marker rule that way, all of them go to `[ ]`, and the same holds for the base.

## Shared-file changes to revisit

Made by `shared_edits.py` and `edits.py` in this folder, from the base commit, so they can be made again after a merge. New text stands in files of its own or in engine §13, world §17 and proof §19. Beside these and the lists of versions:

- `rules-design.md`: header, version table, §1, AUTH byte `39`, a paragraph on code 11, the reserved codes, the declines, §6's list of what a step changes, the pointers to VE1 to VE6 and to the examples, §9, HR-18, HR-24, the map, the references.
- `front-of-path-design.md`: bit 7 of `presentation`, VF1, two rows on later areas made one.
- `front-of-path-specs.md`, `stand-in-specs.md`, `tokens-specs.md`: bounded lines, and a sentence in the header.
- `tokens-design.md`: four sentences that said an amount never comes back or that no approval names its number.
- `engine-design.md`, `world-design.md`, `proof-design.md`: pointers to the new parts, the rows on versions, the counts of manifest lines and mutation kinds.
- `card-year-design.md`: one hop, a paragraph on version 20.
- `tokens_docs.py`, `front_docs.py`: one pattern each. They read the number of mutation kinds at a place where the count of version 20 stands now.

## Forks taken, for Julian

For a reader who does not know the project: the card year is a simulation of invented US credit card accounts. An amount is approved first and *held*, and charged later; once an hour a *step* posts what was charged, and at midnight it ends old holds. A *virtual card* is a second number of the account with a limit of its own. A purchase is *unproven* when nothing shows that the card or its holder was there. Reversing any of these means a new rules version; what is named is the extra cost.

0. **May a stranger with the bare card number put an account out of service?** See the first paragraph of "Fix round". It stands first in the design as well.
1. **Does a virtual card get its amount back when a hold ends without a charge?** Taken: yes. *Case:* a card of 100, an order of 80 that never ships. Yes: 100 again after about a week. No: 20 for the rest of the year. The other side: a merchant approves 100 forty-six times, lets each hold end, then charges all: 4,600. *Rests on* the network's rule that an approval counts as zero after its term. *To reverse:* one condition in the settlement. **The one I would ask a specialist about first**, with the question whether such a late charge can be sent back.
2. **Points for every unproven purchase that passes the limits, or only for approved ones?** Taken: every one. *Case:* an account without credit, 100 declined requests of 30 dollars: its points are gone; the other way it keeps them. *Rests on* room: the issuer, who knows the answer, has no byte. *To reverse:* a byte in the issuer's part of the account; expensive.
3. **The five values** (500, 200, 1,000, 500 dollars; 100 points). *Case:* a typed purchase of 250 is declined; ten purchases of 999.99 on file pass and the eleventh does not. *Rests on* nothing published. *To reverse:* settings.
4. **Requests that the network answers for a silent issuer stay outside.** *Case:* the points are used up, the issuer is silent, five typed purchases of 100: all approved. Inside, none. *Rests on* the rule for US credit programmes. *To reverse:* cheap.
5. **A charge posted before the record leg: no mark.** *Case A:* a merchant charges 40, an hour passes, then he asks for 40: 60 left, right. With the mark: 100 left, wrong. *Case B:* 80 approved, 50 charged, an hour passes, and only then the record arrives: 20 left; 50 would be right. If the record arrives within the hour, 50 are left. *Rests on* the choice that a merchant must not gain without end. Exact in 762 of 1,092 orders. The simpler rule, by which any charge that has arrived prevents the mark, is exact in 444. *To reverse:* one condition, before code is built; afterwards stored bytes change.
6. **Contradicting messages are not repaired.** *Case:* a card of 100. One message says 1, the other 90, and the hold ends: 189 left. *Rests on* room: no byte could keep what was taken. The account's own credit still bounds each approval. *To reverse:* four bytes of an approval.
7. **The amount left stops at 999,999.99 and at the lowest value of 32 bits.** *Case:* as 6 with the greatest limit there is. It never matters when messages agree. *To reverse:* nothing to gain.
8. **A charge on an account whose virtual card was never issued moves nothing.** *Case:* a wrong number, 5 charged all the same, a card of 100 issued afterwards: 100 left, not 95. *To reverse:* one condition.
9. **A purchase overtaken on its way is refused** while points are limited. *Case:* request 8 arrives before request 7, both honest: 7 is declined. Without it a thief counts downwards and pays once. *To reverse:* a list of numbers seen, for which there is no room.
10. **No year changes into version 20 or out of it.** The step from 12 could be defined, with points from the first close and open approvals without a mark; back to 12 a negative amount would read as a huge one.

## Not verified

- No Rust was run, and nothing of version 20 is built.
- Reversals and parts are judged by one small program, not two, against `cc/v7-text` at `8836746e`.
- W1 to W21 of the world leaf are not evaluated by `entry_world.py`; the column "Breaks" of kinds 85 to 90 is read off the definitions, and only W22 and W23 were run.
- The chargeback guide, the form with the stand-in defaults and the chip's specifications were not opened.
- The versions 7 to 9, 11 and 13 to 19 are not under the text.

## For the builders

- `src/wire/consts.rs:6`: `RULES_VERSIONS` is a range up to 4 and has to be a list; `src/run/inputs.rs:55` prints it as a range.
- **No test uses 20 as an unknown version.** Those of unknown versions use 0, 5, 6, 99, 257 to 260, 65,538 to 65,540 and the greatest `u32` (`tests/run-assemble.rs:101`, `tests/world-params/pay.rs:235` and `:597`, `tests/world-check/payments.rs:622`, `tests/proof-core/versions.rs:404`, `oracle/tests/approval_life.rs:1599`, `late_fee.rs:1165`, `payments.rs:154`). 5 and 6 go with the versions before mine.
- `src/proof/check.rs:505`: the reserved bytes take the version; byte 39 leaves them at 20 alone.
- `tests/ops/network.rs:87` and `tests/ops/declarations.rs:40` speak of bytes 32 to 39 of `card.network`; the mask stays.
- `AUTH.card_left` is `u32` at versions 12 to 19 and `i32` from 20 on, in the same four bytes.
- The sum of points must be taken in more than 8 bits (E16), and that of the amount left in more than 32 (E26).
- `card.network` has to pass on one value more in `op_scratch[1]`; the issuer uses it behind five of its own tests.

## Faults found on the way, and mended

- **One misreading broke no example**: a token that sets the mark as well. E15 states the byte of two approvals by tokens now.
- **Three misreadings showed on no stream**: a wrap at the lowest value, no upper stop, and an approval that finds its charge posted and gives nothing back. One seed in twenty is now a stream made for these.
- **The table of mutants marked two rows wrongly as missed**, because it took an example with contradicting legs, where VE5 does not apply. It now says "missed" only when the invariants are silent over every example that the misreading breaks.
- `ENTRY-044` had two obligations in one line.

## Fix round

Head `3282300a`; the section "Last round" below has the head of today, and changes the mark rule. **The rule on request numbers changed**; every other rule of the first round stood. The inspection is `text-inspect/INSPECT.md`; each finding was checked on the models before it was taken.

### The coordinator's call on far-ahead request numbers

**A working reading that the owner has not seen.** From version 20 on, a request without a proof whose number is `network_next + 16` or more is *out of reach*: `card.network` drops it, and nothing changes. No slot byte, no answer, no dead letter, no point, no place in the request limit; in time or late, whatever the limits are (HR-E12, design §2.4, `ENTRY-058`, `-059`, `OPS-149`, `-150`, E36 to E39 and E45). Proven requests may have any number.

- **Why.** One request of one cent on file with the last number of the run, approved or not, left the whole account, chip included, without an answer for the rest of the run. I rebuilt this and the inspector's table: all his rows come out.
- **Why a drop and no answer.** `card.network` is not the first operator, and an operator behind the first can pass or drop and cannot reject. The first, `card.edge`, can reject and does not see the account. The answer and the log are the issuer's, and the number lies beyond the log. No change under `crates/**` or `conformance/**` is needed. What the engine lacks for an answer is a dead letter from an operator behind the first; if it gets one, this drop should become it.
- **The price to an honest cardholder.** Fifteen of their own requests lost in a row: nobody notices. After sixteen, every purchase by typed number, stripe or number on file gets silence until a proven one arrives. That one moves the window and is itself unanswered in that hour; from the next settlement step on all is well (E39). A cardholder who never uses the chip stays shut out.
- **What a stranger can still do.** One request for every sixteen numbers left ends the account within minutes: 16 for a run of 256 numbers, 128 for 2,048. One an hour, sixteen numbers on, silences it for as long as he goes on. **Sixteen in an hour** still fill that hour's log, and a chip purchase in the same hour gets no answer; the next hour works. A hundred use the points up until the close. `entry_check.py lockout` plays all of it.
- **Can points be charged before the log is written?** They are already: `card.network` charges them before `card.issuer` writes. It does not help, because a request refused with 11 takes a log entry and raises the number too. A stricter form would make a leap cost a point a number and drop whatever fails the test: then a stranger gets 100 numbers a cycle. Its price is that an honest purchase above its ceiling gets silence and not a decline, and it protects nothing where points are off.
- **The other side of the fork** is the old behaviour: any number, one request ends the account, and nobody is ever shut out by losses. The inspector would state the weakness and leave it, since the remedy is in the numbers. *To reverse:* one condition in `card.network`, two lines, five examples.

### Each finding

| Finding | Done |
|---|---|
| B1 `limited` cannot be generated | fixed. `hold_days` 5; the generator refuses fewer days than clearing lags. 4,127 records, 1,682 requests, 198 by thieves, 191 with code 11. Refused by the ceiling alone: swiped 41, keyed 3, on file 8, online 33; by the points alone 18 for a thief and 34 for others; approved after the close 34; proven above every ceiling 77; proven after a refusal by points 33; the network above a ceiling 12, with points used up 5; approved only because an amount came back 15; `CLEARED` 22 and `EXPIRED` 16 among marked approvals at the end. The floor for late charges moved to mutation: kind 46 applied 150 times (`WORLD-678`; 20 of its 318 targets are marked). Kind 18 applied 12 times gives requests out of reach (`WORLD-679`; 1,037 of 1,682 targets) |
| B2 the lock-out | fixed, above. Design §3.1, the decision page and the forks have the table |
| B3 `OPS-080` | the base's, not touched. **`cc/v12-text` at `e80b6235` bounds it to "6 to 11".** `OPS-141`, `-144` and `-145`, and whatever reads note 7 (`ENTRY-019` to `-022`, `PROOF-1508`), rest on it. The base's `WORLD-509`, W11 for `CREDENTIAL` and the slot filling of `PROOF-1462` reach `limited` and `PROOF-1508` too |
| 46 a year; 1,600 in an hour; 20,999.80; the promise on a card of 100 | fixed, with the condition in the same sentence, on both pages. Played by `entry_check.py year` and `bound` |
| the mark rule read from `posted` | taken in the last round, below. In this round it was **not taken**: on the 1,092 orders it is exact on 762, the text's on 444, and never farther off, but not exact on 330. Stated as the alternative in design §15 with E24's second account (90 left, not 60). The inspector recommends it; I agree that it is nearer, and it is cheap to change |
| the other half of the price (95 charged on 80) | fixed: design §5.1, E44 |
| C1 and C2 | taken as VE7 (points) and VE8 (order); VE9 says that a request out of reach changes nothing; `ENTRY-061` to `-064`, `PROOF-1526`, `-1527`. VE3 stays. Of the 25 rows that the checker of images misses they find 21; the four others are named in `PROOF-1527` (two of them break an older line on some stream). Your last row of the list, the wrap at the lowest value, is found by VE1 over E26 and by nothing on random streams. Three wrong programs pass every invariant on streams: design §8 names them |
| four model errors that break no example | E40 to E43 are examples now, and in the misreadings. One stream in twenty (`rare`) is made for the shapes that random draws do not meet |
| requirement lines held to nothing | `entry_docs.py facts` holds 943 numbers and names, the lines included. I planted the errors that your page names on the lines and the decision page again: all are noticed. What only reading guards is listed below |
| 45 vectors without all parameters | fixed: every vector writes all |
| `ENTRY-003`, `-037`, `-039` to `-041` against versions 13 to 19 | the head of the leaf says what "the version below" is; the join must read them again |
| `ENTRY-014` and byte 38 | fixed |
| Python VE5 wider than `ENTRY-046` | said in proof §19 |
| "18 pass every invariant" | gone; with VE7 to VE9 three are left (E26, E42, E43) |
| sources (3.1.2, four exceptions of 3.3.1, 2.2, "at the latest") | fixed. The regional tables of 2.8 and the chargeback guide remain unread |
| mid-year, "only pairs are 4 under 5" | fixed, with the reason of `cc/year-change-text`: approvals of the first part lack their mark |
| patterns in `tokens_docs.py`, `front_docs.py` | each accepts both texts now. Run on `cc/v12-text` `ace46660` and, with the same change, on `cc/fop-text` `6f4a22e4`: `lines`, `facts`, `planted` ok. Not run on the final heads, where both files differ: take theirs and this one pattern |
| waiting examples have one program | open: the join needs a second one, and nobody owns it |
| ids that collide | not renumbered |
| `INV-013` comma, "and" in the draw concerns **(base)** | not touched |

### For the joining step: version 10 and tokens are final and end code 8

A leg that fails the keyed check is a dead letter before the network. The lines below are right on this branch's base and have to change with the join.

| Place | Then |
|---|---|
| design §2.3 row "refused for its presentation"; decision page and leaf, "Words" | goes |
| design §4 row 5, "five of the issuer's tests"; engine §13 "the first four of these tests" | goes; four; three |
| design §7, second equality; `ENTRY-013` | "proven" for "proven or refused" |
| `ENTRY-017`, `-018` | "proven or claimed" can go |
| `ENTRY-015` "`TOKEN-039` to `TOKEN-042`"; `ENTRY-020` "`TOKEN-032` to `TOKEN-036`, `TOKEN-039` to `TOKEN-041`" | **`TOKEN-036` and `-039` are gaps**: "`TOKEN-040` to `-042`"; "`TOKEN-032` to `-035`, `-040`, `-041`" |
| `ENTRY-027`, `-052`, `-053` | result 1 or 2 |
| `ENTRY-037`, `-055`; `TOKEN-060`, `-077`; `STANDIN-052`; the counterpart table | codes 0 to 7, 9, 10, 15; the list made again |
| `ENTRY-058` and `OPS-149` | "claimed or refused" becomes "claimed"; "not 1" stays right |
| `OPS-109`, `-112`, `-129` to `-131`, `-144` | the final text of the tokens, bounded to 19 |
| E07 request 3 (logs `0x16894b`, `0xb116894b` lose the 8), E13 row and column "presentation", E36's chip without a value | a dead letter each; results to be computed again |
| `rules-design.md`, response codes; `PROOF-1470`, `-1506`, `-1516` | 8 is reserved; read again |

### Rests on reading alone

Of the 168 new lines, 76 have a number, a field or a word that the check holds to the models; the rest of their sentence it does not hold. 92 it holds to nothing but form, version bound and cited ids:

`ENTRY-003`, `-005`, `-014`, `-039`, `-043`, `-048`, `-050`, `-054` to `-057`, `-060`, `-063`, `-064`; `OPS-140`, `-143`, `-146` to `-148`; `TICK-049`; `SETTLE-098`; `RUN-245`, `-246`, `-248`, `-249`; `WORLD-645` to `-650`, `-654` to `-661`, `-663` to `-666`, `-668`, `-670` to `-677`; `PROOF-1480` to `-1482`, `-1484`, `-1486` to `-1489`, `-1491` to `-1493`, `-1495` to `-1498`, `-1500` to `-1504`, `-1506` to `-1509`, `-1511` to `-1523`, `-1525` to `-1527` (the exceptions named in `-1527` are held by `entry_docs.py mutants`).

One planted error I tried got through as well: "within reach" for "out of reach" in `ENTRY-004`.

### What was run

31 December, Python 3 with `nice -n 15`, at most two processes, no suspend during any run, on the files of the head.

| Command | Result |
|---|---|
| `entry_check.py examples`, `raised` | 45 of 45 in both models, 1,626 values each; 566 changed and 434 deleted, all noticed |
| `compare 400 0` | 80,769 records, 19,578 restarts, 0 differences, 0 violations; 605 requests dropped, 1,571 with code 11; 390 streams equal at 12 and 20 in both senses |
| `misreadings 60`, one run | **70 of 70** show on a stream and break an example; three pass every invariant |
| `mutants` (`entry_docs.py mutants`) | 70 rows as the text has them, 25 marked |
| `planted`, `bound`, `year`, `lockout` | 9 of 9; every figure above |
| `write 100`, `vectors` | 100 vectors, 12,043 records, 0 differences |
| `entry_waiting.py`, `raised` | 11 examples, 149 values, all noticed; still one program |
| `entry_world.py` | as under B1 |
| `entry_docs.py lines`, `facts`, `planted`, `changed ace46660` | 3,342 lines, 168 of version 20, 30 end at 19; 943 numbers and names, each noticed; all 3,174 old lines are there with their marker |
| `tokens_docs.py`, `front_docs.py`, `standin_docs.py`: `lines`, `facts` | ok on this tree |
| `tokens_check.py`, `front_check.py`, `standin_check.py`: `examples` | 40, 31 and 66, all equal |

153 old lines have another wording now, 63 of them `[x]`. Six got more than a version: `AUTH-010` `[x]`, `LIMIT-020`, `LIMIT-047`, `STANDIN-042` and `OPS-087` except a request out of reach, and `OPS-013` `[x]` ends at 19, since `card.network` drops from 20 on. All six would be untrue at 20 as they stood. `AUTH-010` and `OPS-013` describe code that is built; for the versions that it knows nothing changes.

One slip of mine on 30 December: I stopped a run of my own by a name pattern and not by its process id. The pattern was the path of my own scratch script; nothing else could match it.

**Not verified.** No Rust of version 20 exists. The inspector's Rust run is on `b757be3c`, not on this head. His run, by his file: 826, 234 and 74 passed, none failed, no suspend. This round changed neither passage that a Rust test reads (`tests/proof-errors.rs:164`, `tests/proof-core/versions.rs:606`). Nothing was run against `7d730d73` or `e80b6235`. Whether "HR-E12 drops" suits the fault schedules of the engine was read off its verdict table, not tried.

## Last round

Head `97918035`, not pushed. Each point was checked before it was taken; none was refused.

**1. The mark rule is read from `posted`. A working reading that the owner has not seen.** The first record leg sets the mark only where `APPROVAL.posted` is 0: a charge that a step has posted prevents it, and one that has merely arrived does not. Changed: `ENTRY-027`, `ENTRY-043` (VE2), `OPS-146`, HR-E10, design §5.1, §8 and §15, E24, E44, the new E46, the waiting page's sentences on the mark, both models, the invariants' bookkeeping and the vectors. E24, E44 and E46 were worked by hand first. On my count (`entry_check.py orders`) 762 of 1,092 orders are exact, 165 leave too little and 165 too much; the rule before: 444, 324, 324. Nearer in 318, farther in none. *Price:* a checker needs the steps between the two records, and with the ingress it has them.

**2. Whose numbers.** The table in design §3.1 now holds for a cardholder with numbers of his own. After sixteen requests 15 more of his purchases get no answer, after a hundred 99, chip included, which is 18 days at 2,048 a year. The decision page says the same. The walk needs no knowledge of the account's place and no point; both are said, for a request above its ceiling and for one with the wrong issuer. That a chip without a value walks as well is true of this base only and is left out.

**The honest price** is measured again with requests at random times (`entry_check.py outages`, 400 accounts, draws of my own; the inspector's figure in brackets): 48 hours of outage bring 17 accounts to the drop (13); 96 hours 162 (139), with 243 purchases dropped (237); with nothing ever proven 372 are dead (379). The figures differ as random draws do. The option of paying for leaps no longer says "cannot be done".

**3. `OPS-011`** `[x]` has the exception that `AUTH-010` got. **4. `ENTRY-064`, `PROOF-1526`** ask for VE7 on a TICK, with the AUTH and LEDGER slots of every account. The Python check did so already.

**5. For the joining step**

- `WORLD-645` and `WORLD-646` stand in the final tokens text (`cc/v12-text` `e80b6235`) with another meaning. This branch's two have to move with the other 90 ids. Nothing is renumbered here.
- **B3 is closed there and not here.** In this tree `OPS-080` still says "6 or higher" and contradicts `OPS-141`. **Code lanes start only from the joined tree.**
- `WORLD-645` at `e80b6235` (W11 for a `CREDENTIAL`) and its exception for `WORLD-509` hold for version 12 and have to be carried to 20.
- After the join a request that fails the keyed check raises no number. For the reach it counts as lost: sixteen in a row shut an account out as an outage does.

**Run on the files of the head**, no suspend: 46 of 46 examples in both models, 1,664 values each; 580 changed and 446 deleted, all noticed; 200 streams, 40,272 records, 9,890 restarts, 0 differences, 0 violations; 100 vectors, 11,815 records; 9 planted images; the seven misreadings that touch the mark, one of them new (71 in all), each on a stream and an example; 71 rows of mutants; `entry_docs.py` `lines`, `facts`, `planted` (975 numbers and names), `changed`; the document checks and examples of versions 6, 10 and 12; `entry_world.py` unchanged. **Not run again:** the 64 other misreadings on streams, since no model changed elsewhere; Rust.

154 old lines have another wording now, 64 of them `[x]`.
