# Rules version 20, limits by entry method and giving back to a virtual card: for the inspector

Branch `cc/entry-text`, base `cc/v12-text` at `ace46660`, head `b757be3c`, not pushed. Worktree `/home/julian/Projects/nanocrick-entry-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/entry-limits/`. Source: `decisions/entry-limits.md` on `cc/sk-entry-limits` at `05fed9db`.

Read in this order: `rules/entry-limits-design.md`; `rules/entry-limits-examples.md` (E01 to E08, E13, E19 to E28, E32); `rules/entry-limits-specs.md`; `decisions/entry-limits.md`; `rules/entry-limits-waiting-examples.md`; then engine §13, world §17, proof §19.

## Where the text differs from the rulings page and the source: please decide

1. **4,600 dollars in a year, not 5,200.** The page takes 52 holds of 7 days. A hold ends in a step at midnight, and the next approval is confirmed after that midnight, so from the second on each takes 8 days: 46 approvals in 366 days. With 30 days 12, as the source has it. The upper bound with no time lost would be 53. Design §5.3 has the arithmetic; `entry_check.py year` plays it.
2. **A virtual card never capped charges.** The page calls the price "a card limited to 100 dollars can be charged up to 5,200". One charge above its approval is posted in full in every version. What this version gives up is the cap on the sum of the approvals, and the text says that.
3. **With version 7 the figure is no bound.** A merchant who reverses and later charges need not wait for a hold to end. Only `N`, the points and credit are left. The waiting examples have the case.
4. **A charge before the record leg prevents the mark** (new). As the source has it, a merchant who charges first and asks afterwards would get his amount back at once, every time. The price is E24, second account: 30 of 100 dollars stay used up when decision, lower charge and record leg meet in that order in one window.
5. **An upper stop at 99,999,999** (new). Contradicting legs could otherwise lift the amount left far above any card's limit.
6. **An account whose card was never issued does not move** (new). Otherwise a card issued later would start with less than its limit.
7. **No switch "giving back: on".** The source lists it as a parameter. It is a rule of the version.
8. **With stand-in the bound is 25,499.90 dollars in a cycle**: 9,999.90 by points and 500 a day on up to 31 days. Across a close it is 19,999.80 within minutes. The page has only "below 10,000".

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
2. **The lock-out** is stated with its cost: 100 requests of one cent (E04), and one request with a very high number, which is older than this version.
3. **One order of the tests**, design §4: route 4, token 9, card number 9, open 3, presentation 8, request limit 5, entry test 11, controls 10, funds 2. E13 has code and points for every pair. An overtaken number and used-up points cannot be told apart from any slot.
4. **The network needs not know a repeat.** Every accepted `AUTH_DECIDE`, routed or not, raises `network_next`, so a repeat is always below it.
5. **Confirming moves nothing**; every other change of use does, as one sum for each approval (E19 to E22, E31).
6. **Contradicting legs** give 150 or 189 on a card of 100 (E27). Defined, not closed.
7. **Versions 12 and 20 agree** byte for byte without a virtual card number when no limit is set, or when everything in time is proven or refused. A virtual card number ends the equality, since the mark is written.
8. **No mask, kind or payload field is new.** Byte `39` is inside `32..40` of `card.network`. A third value of `op_scratch[1]`, 7, says "in time, refused by the entry test".
9. **A copied chip is not detected**: one place, design §9.

## What no check sees

Design §9. Beside it, 18 of the 56 misreadings pass every invariant, over the examples and over the first 8 streams that show them. Design §8 names them: another order of the tests, points for the wrong request, limits that are too strict, and a passed number that is let through. Proof §19.6 marks 21 rows as missed: over the example that the row names the checker says nothing. Five of these 21 it does notice on some stream, and two of the 18 are shown by the table E13 alone and so have no mark.

## What outside reading changed

Read as text: Transaction Processing Rules, 9 June 2026 (in part); Security Rules and Procedures, 4 August 2026 (in part); a fact sheet on smallest and largest amounts, February 2015; 12 CFR 1026.12(b) with comments 12(b)(2)(iii)-1 to -3. Design §12 has the places. No PDF and no extract is in git.

| Statement | Result |
|---|---|
| An issuer's ceiling, count or sum by entry method | **in no text**. All five values are house rules, and each place that shows them says so |
| Late requests stay outside, because a US credit programme may not go below the network's defaults | **in the text** (2.2.2, US part); the defaults themselves were not opened |
| The approved amount is zero after its term | **in the text** (2.8). That the late charge can be sent back is **not**: the chargeback guide was not opened, and the text claims nothing |
| Floor limits | the word is not in the processing rules |

## Numbers taken

`RULES-ENTRY` 001 to 057; `ENGINE-OPS` 140 to 148; `ENGINE-TICK` 049; `ENGINE-SETTLE` 095 to 098; `ENGINE-RUN` 245 to 249; `WORLD` 645 to 677; `PROOF` 1480 to 1525. Draw concerns 22 and 23, mutation kinds 85 to 90, set `limited`, defective subject D40, claim E1, house rules HR-E1 to HR-E11. From the allotment: version 20, response code 11, AUTH `39`, bit 7 of APPROVAL byte `1`, VE1 to VE6. AUTH `39` and the bit were free on the base. AUTH `46..48` and payload `22..24` are untouched.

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

1. **Does a virtual card get its amount back when a hold ends without a charge?** Taken: yes. *Case:* a card of 100, an order of 80 that never ships. Yes: 100 again after about a week. No: 20 for the rest of the year. The other side: a merchant approves 100 forty-six times, lets each hold end, then charges all: 4,600. *Rests on* the network's rule that an approval counts as zero after its term. *To reverse:* one condition in the settlement. **The one I would ask a specialist about first**, with the question whether such a late charge can be sent back.
2. **Points for every unproven purchase that passes the limits, or only for approved ones?** Taken: every one. *Case:* an account without credit, 100 declined requests of 30 dollars: its points are gone; the other way it keeps them. *Rests on* room: the issuer, who knows the answer, has no byte. *To reverse:* a byte in the issuer's part of the account; expensive.
3. **The five values** (500, 200, 1,000, 500 dollars; 100 points). *Case:* a typed purchase of 250 is declined; ten purchases of 999.99 on file pass and the eleventh does not. *Rests on* nothing published. *To reverse:* settings.
4. **Requests that the network answers for a silent issuer stay outside.** *Case:* the points are used up, the issuer is silent, five typed purchases of 100: all approved. Inside, none. *Rests on* the rule for US credit programmes. *To reverse:* cheap.
5. **A charge that comes before the record leg: no mark.** *Case A:* a merchant charges 40 first, then asks for 40: 60 left, right. With the mark: 100 left, wrong. *Case B:* 40 approved, 10 charged, and only then the record arrives, all in one hour: 60 left; 90 would be right. *Rests on* the choice that a cardholder may lose a little rather than a merchant gain without end. *To reverse:* one condition.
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
