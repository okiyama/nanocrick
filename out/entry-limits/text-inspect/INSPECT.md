# Inspection of the text of rules version 20 (limits by entry method, and giving back a virtual card's amount)

Branch `cc/entry-text`, commits `ace46660..b757be3c`, read in `/home/julian/Projects/nanocrick-entry-text`, 30 December 2026. "Design" is `rules/entry-limits-design.md`, "decision page" is `decisions/entry-limits.md`. Ids are given without `NC-GYM-CARD-`. Paths are under `docs/intent/gym/card-year/` unless they say otherwise. A finding marked **(base)** stands in `cc/v12-text` already.

## Verdict: DO NOT MERGE

Code lanes should not start from this text as it is. The named stream on which the proof of this version rests cannot be generated: its settings are refused by requirement lines that have code. And the design tells the decider a price of the limits that is much too low. A third fault comes with the base. All three are closed in the documents alone.

The payment rules themselves are sound. My own model, written from the text, agrees with every worked example, every vector and both of the author's models. No rule has to change for the blocking findings.

## Blocking findings

**B1. The world set `limited` is refused by the program that has to generate it.**
- *Place:* `world/world-specs.md` `WORLD-651`, `WORLD-669`; `world/world-design.md` §17.2 (values, counts, the row "Both directions") and §17.5.
- *What is wrong:* `WORLD-651` gives `limited` `hold_days = 2` and keeps the five `clearing_lag_weights` of `credentialed` (55, 30, 10, 3, 2). `WORLD-376`, `-377` and `-385` are marked `[x]`, and this branch reworded them to name version 20. They refuse a `hold_days` below the number of weights: `generate` and `validate` with exit code 64, the manifest reader with 65. The code does so in `gym/card-year/src/world/params.rs:690-693`. So no line that runs `limited` or a mutation of it can be met: the floor `WORLD-662` to `-669`, the mutation kinds 85 to 90, and `PROOF-1488` to `-1497` with what builds on them.
- *It is more than a wrong number.* `WORLD-669` asks the stream for a marked approval with the flag `AFTER_END` and for a settlement step that lowers a `card_left`. Both need a charge after the end of a hold. A well-formed stream has none (property W19), and `PROOF-186` `[x]` makes the invariant checker report any flag on one. Design §17.5 of the world says the same two sentences later ("late ones come from mutation"), so the text contradicts itself.
- *How I know:* the author's generator lacks the check, so I ran it and judged its stream by W19 (`model/w19.py`). With `hold_days` 2, 64 of 344 clearings break W19, 4 marked approvals carry `AFTER_END` and 4 steps take more. With 5 or 7 all three counts are 0.
- *Smallest change:* `hold_days = 5` in `WORLD-651` and §17.2, and the counts again. At 5 the stream has 4,127 records, 1,682 requests and 191 with code 11, and **every other line of the floor still holds** (each ceiling alone, the points alone for thief and cardholder, 15 purchases that needed an amount that came back). Take `AFTER_END` and the lowering step out of `WORLD-669` and require them of a mutated stream: kind 46 `clearing_after_expiry` makes both, if it is applied often enough to meet a marked approval. `hostile-limited` applies each kind once, and that need not suffice. Take "and pays more only for a charge in the window in which the hold ends" out of §17.5: it is not true either. Give `entry_world.py` the check of `WORLD-376`.

**B2. The price of a stranger's requests is stated far too low, in the place where the decider reads it.**
- *Place:* design §3.1, second paragraph; the decision page, "What is given up", first item; the rulings page repeats it.
- *What is wrong:* §3.1 says of one request with a very high number that it "does nearly as much" as a hundred: lower numbers are overtaken, and honest *claimed* requests fail. The decision page names only the hundred requests, says that the lock-out lasts "until the cycle closes" and that "chip, phone and confirmed purchases go on", and is silent on the one request that does worse. That request also moves `window_next` (`ENTRY-022`, and `window_next` since version 1). After the next settlement step every lower number lies behind the window, and **every purchase of the account, chip included, gets no answer for the rest of the run.** The request need not be approved: one above its ceiling, answered with 11, does the same and uses no point.
- Sixteen requests of one cent in one hour do less, and it is unsaid as well: the log of that window is full, and a chip purchase in the same hour gets no answer.
- *How I know:* played in my model (`model/lockout.py`):

| The stranger sends, on file | Chip, same hour | Chip, next hour | Chip, 30 days later |
|---|---|---|---|
| one request of 1 cent with the last number of the run | approved | no answer | no answer |
| one of 1,000.01 dollars with that number: code 11 | approved | no answer | no answer |
| sixteen of 1 cent, the next free numbers | no answer | approved | approved |
| a hundred of 1 cent, the next free numbers | no answer | approved, on file 11 | approved, on file again |

- The weakness is the base's. `cc/fop-text` states it since `6f4a22e4` (its §5.4, F34 and F35), and adds what matters here: a limit on claimed requests could shorten this only where it is tested before the log, the window and the count are touched. Version 20 tests it after them.
- *Smallest change:* rewrite the paragraph in §3.1 with these rows, point to the front of the path's §5.4, and correct the first item on the decision page. No rule changes. Whether version 20 should also close it is a new fork; see "The forks".

**B3 (base). `ENGINE-OPS-080` contradicts `ENGINE-OPS-141`.**
- *Place:* `engine/engine-specs.md`. `OPS-080` says "Where `R` is 6 or higher" that `card.network` sets `op_scratch[1]` to 1 for a leg with the right issuer that is in time. `OPS-141` says 7 when that leg fails the entry test. A builder who follows `OPS-080` never sends the refusal, and no limit works.
- *How I know:* by reading. The same line contradicts `OPS-129` already, which is finding B1 of the version 12 inspection.
- *Smallest change:* the one of that inspection, `OPS-080` bounded to "6 to 11". Nothing is needed here if it lands first.

The other three blocking findings of the version 12 inspection (`WORLD-509`; property W11 for a `CREDENTIAL`; the slot filling of `PROOF-1462`, which `PROOF-1508` uses) also reach version 20 streams and tests, and are not repeated.

## The four corrected figures

| Claim | What I found by my own play | Is it said where the decider reads it? |
|---|---|---|
| **46 approvals a year, 4,600 dollars on a card of 100** | Right for a merchant who charges **no more than was approved**: 46 with holds of 7 days, 12 with 30, 184 with 1. The first is made on the day before the year, the last on day 359. | The figure is on the decision page. The condition is not in the same sentence: "A merchant who charges everything late takes 46 times its limit in a year" is false as it stands |
| **The virtual card never capped charges** | Right. Sixteen approvals of 1 cent in one hour, each charged 100 dollars: 1,600 dollars in an hour on a card of 100, at version 12 and at 20 alike. Version 20 then approves nothing more (the amount left is −1,500 dollars); version 12 still has 99.84 left. So version 20 is the *stricter* one here, and the text does not say so | As one half-sentence ("a single charge above its approval was never capped") without a figure. There is **no yearly bound at all** on this branch |
| **Version 7's reversals** | By reading and by W07: approve, reverse, approve again gives any number of approvals, bounded by credit, and by points only when the purchase is not confirmed | Design §5.3 says it, the decision page does not. It should say in one sentence that 46 is a figure of this branch alone |
| **A silent issuer: 25,499.90 in a cycle; 19,999.80 across a close** | Both right. **There is a higher one across a close: 20,999.80 dollars within minutes in 26 approvals**, the 19,999.80 by points and stand-in's 500 dollars on each side of midnight | The two facts stand in separate rows of design §3 and are never added. The decision page has neither figure; it says "9,000" and "no division of the points brings 10,000", which a reader will take for the bound |

**What a cardholder who set 100 dollars may be promised**, in plain words: *the card approves nothing beyond what is left of the 100. It does not limit what a merchant bills.* A bill above the approval, or after the approval has lapsed, is posted in full. It then counts against the card, so the card approves less or nothing afterwards. I recommend this sentence on the decision page in place of the first half of the item "The virtual card as a hard cap".

The arithmetic of 46 is right: `1 + (365 − 7) div 8 + 1`.

## The three rules added without a draft

**1. A charge before the record leg prevents the mark.** The case that needs it is real (E24, first account). I played all 1,092 orders of one approval of 80 dollars with up to two charges, before, in and after its window, against the amount really used (`model/orders.py`):

| | Exact | Too little left | Too much left |
|---|---|---|---|
| Charge after the record leg, or none: 414 streams | 414 | 0 | 0 |
| Charge before the record leg: 678 streams, **the rule of the text** | 30 | 324 | 324 |
| the same, "mark unless the approval's `posted` is not 0" | 348 | 165 | 165 |
| the same, "always mark" | 341 | 85 | 252, by up to 95 dollars |

- The text states only the price "what was not charged stays used up". **The other half is missing:** 80 approved, 95 charged before the record leg, and 20 is left instead of 5.
- **There is a more exact rule at no cost.** Bit 1 of `legs` says that a charge has *arrived*. `posted` (APPROVAL byte 56) says that one was *posted*, which is what matters: only then has a settlement step already passed over the unmarked approval. Since version 12 that byte lies in `card.issuer`'s own zone (`OPS-124`), so it may read it. `OPS-136` and `-138` forbid writing there, not reading. With it E24's second account has 90 left, which is right, instead of 60. It needs `ENTRY-027`, `ENTRY-043`, `OPS-146`, E24 and VE2 changed. I recommend it, and it is a fork for the author.
- The Decisions table says that marking all the same is exact "when decision, charge and record leg meet in one window in that order". It is exact in more cases than that; the sentence should not claim the list is complete.

**2. The upper stop at 99,999,999.** Needed only by legs that contradict each other: a decision for little, a record leg for much, several times (E28). It gets nothing wrong that is not wrong already. It does not stop the amount from passing the *card's own* limit (150 or 189 on a card of 100, stated in §5.4). A stop at the card's own limit would be better and has no byte to stand in. Keep it.

**3. A card never issued does not move.** Needed by E30: a record leg names the number of a card that was not issued yet, a charge follows, and a card issued later would start below its limit. I found no case that it gets wrong and no simpler rule.

## Giving back

- In all 1,092 orders the amount left was never above the card's limit, never wrapped, and my model and both of the author's gave the same bytes. By hand first: the seven rows of design §5.2 and the two of §5.4 are right.
- With legs that agree the lower stop cannot turn a debt into money: the argument in §5.2 holds.
- **Do the author's special streams reach the cases?** Yes, and only they do. Counted over his streams 0 to 199 with model A (`model/reach.py`):

| | The 10 streams made for it (seeds 14, 34, ...) | The other 190 |
|---|---|---|
| An addition that would fall below the lowest value | 141, in all 10 | 0 |
| One that would pass the highest value | 6, in 5 of them | 0 |
| An approved decision that finds its charge posted (rule 3) | 11, in 5 of them | 0 |

  The last two are thin: six and eleven events in ten streams. My own 300 streams reached the upper stop 4 times. In the rerun of the misreadings the missing upper stop showed on one stream of 60. E23, E26 and E28 carry these three cases, and the Rust suites should not rely on random streams for them.

## Points

- **Boundaries**, each played: an amount at the ceiling passes; one cent more fails and costs nothing; 99.99 dollars costs 1 and 100.00 costs 2; 100 points used up exactly passes; one point too many fails and leaves room for a cheaper request; a cost above 255 does not wrap; 0 switches a ceiling or the points off; a proven, late, unrouted or repeated request and one with a bad token cost nothing. All as the text says.
- **The step after a close.** Points come back with the settlement step, not at midnight. §9 says so.
- **The lock-out** is B2. The price of the hundred requests is right: 100 requests, 16 approvals of 1 cent.

**What depends on the front of the path.** That fix round has decided while I worked. `6f4a22e4` on `cc/fop-text` makes a leg that fails the keyed check a dead letter: no log entry, no request number moved, no limit used, and response code 8 is free again. This does not close B2, because a typed or on-file claim needs no key. These places of this branch then say something that no longer exists:

| Place | What changes |
|---|---|
| Design §2.3, row "refused for its presentation" | goes |
| Design §4, row 5 (code 8, issuer), and "used behind five of the issuer's tests" | goes; four |
| Design §7, second equality ("proven or refused"); `ENTRY-005`, whose premise becomes the plainer "no claimed request in time" | "proven" |
| `ENTRY-013` ("because it is proven or refused"); the words paragraph at the head of the specs; the decision page, "Words" | "refused" becomes a dead letter |
| `ENTRY-018` by `TOKEN-034`; `ENTRY-037` (code 8); `ENTRY-055` and the counterparts of `FRONT-040`, `-046`, `-048`, whose result field has two values, not three | reword |
| E13, row and column "presentation" in both tables | go, 21 cells in each |
| Engine §13.1 ("every `AUTH_DECIDE` raises `network_next`, routed or not"): true of accepted ones only | one word |
| Engine §13.2 ("the first four of these tests"), `OPS-131`, `-144` | three |
| `OPS-109`, `-112`, `-129` name an `op_scratch[0]` that is neither 1 nor 2 | goes with the base |
| `rules/rules-design.md`, the two paragraphs on response codes | code 8 reserved again |
| `PROOF-1506` sets `forged_claim_permille` 0 so that the stream has no claimed request; dead letters appear in it instead of code 8 | still true, reread |
| World kind 88, §17.3 and `WORLD-653`: a thief's request only claims | unchanged |

`FRONT-*` lines are renumbered or removed there, so the counterpart table of `rules/entry-limits-specs.md` has to be made again.

## The 56 misreadings

Rerun at the head, all 56 in one run of the committed files: `entry_check.py misreadings 60`. Every one breaks a worked example. 55 also show on one of the first 60 streams; the 56th ("a passed number is refused although points have no limit") shows on none of 60 and on one of 200. So the author's page is right only with more streams than its table names.

Proof §19.6 marks 21 rows as missed by the invariants. I get the same 56 rows and the same 21 marks. The claim "18 pass every invariant" (design §8) does not come out exactly:
- *The last point cannot be used* is listed there as passing all of them. On one of the 60 streams it breaks VE5. Take it out of the list, or say "nearly always".
- *The amount left wraps at the lowest value* broke nothing on the three streams that show it, because `ENTRY-046` leaves out an account where a stop acted. E26 catches it.

**Two cheap invariants close the list.** I wrote both as checks of one record at a time, reading only the account's slot before the record (`model/recount.py`). They work out no answer and no money. Both are silent on the right model over 33 example streams and 40 random ones:
- **C1, points exactly:** over a decision leg the points rise by the cost when the request is limited, fits and is fresh, and stay otherwise; a step sets them to 0 exactly when it closes a cycle. VE3 asks only that enough was paid.
- **C2, order:** codes 1, 2 and 10 stand on a claimed request in time only when it passes the entry test. Code 11 stands only when it fails, the account is open, the virtual card is good and the request limit is not used up.

| Misreading that the invariants miss | Example that catches it | C1 or C2 |
|---|---|---|
| late request pays | E07 | C1 |
| only an approved request pays | E04, E17 | C1 |
| above its ceiling pays | E14 | C1 |
| does not fit, uses the points up | E08 | C1 |
| passed number pays | E08 | C1 |
| last point cannot be used | E18 | C1, C2 |
| a begun 100 dollars counts in full | E12 | C1, C2 |
| passed number is let through | E08 | C1, C2 |
| passed number refused with points off | E09 | C2 |
| a ceiling, or the points, of 0 let nothing pass (two rows) | E16, E09 | C1, C2 (the ceiling; I did not run the points) |
| points never come back | E10 | C1 |
| entry test before the request limit | E14 | C2 |
| entry test before the open account | E13 only, a table of answers | C2, on a random stream |
| entry test behind the controls | E32 | C2 |
| entry test behind the credit | E13 only | C2, on a random stream |
| beyond the log pays nothing | E11 | C1 |
| account not open pays nothing | E17 | C1 |
| bad virtual card pays nothing | E06 | C1 |
| bad token pays | E15 | C1 |
| no route pays | E07 | C1 |
| wraps at the lowest value | E26 | neither |

The other two marked rows (not counted by the request limit, E14; holds credit, E32) broke an older invariant or VE5 on a stream. I recommend C1 in place of the second half of VE3: `ENTRY-005` to `-013` say it already, and the checker has the stream at hand.


## The requirement lines

- Counted by my own script (`model/lines.py`): 3,174 lines at the base, 3,329 at the head. No id twice, none lost, no marker changed. 155 new lines, all `[ ]`: `ENTRY-001` to `-057`, 98 in the other leaves. 147 old lines reworded, 61 of them `[x]`. The list `changed-lines.md` names exactly these 147, but heads the seventeen `TOKEN` lines with `rules/rules-specs.md`; they stand in `rules/tokens-specs.md`.
- **The 147 only bound or correct.** Every difference is a version added to a list, "or higher" made "to 19", a section range, or the exception for byte 39 in `INV-013`. The 61 `[x]` lines say nothing new of a version that has code: they add 20 to a list, and the header of the specs says that a version without code is not counted. The Rust of today refuses 20, so those 61 are true of 20 only when it lands; the header allows that. For three of them (`WORLD-376`, `-377`, `-385`) the addition is what makes B1.
- 29 old lines end at 19, each with a counterpart. Beyond `OPS-080` I found no old line saying "or higher" that contradicts version 20.
- **Allotment.** AUTH byte 39, code 11, VE, HR-E: as `vfinal/ALLOCATION.md` gives them. Bit 7 of APPROVAL byte 1 is given on the rulings page only; `ALLOCATION.md` has no entry for it and should get one. Nothing allotted to another area is newly used. AUTH `46..48` and payload `22..24` are untouched. No card network is named in a specs file.

**The two changed search patterns.** Neither checker is safe on its own branch's text with the change:
- `tokens_docs.py` on `cc/v12-text`: `lines` ok, `facts` **FAILS**. The new pattern looks for "the first 84 those of 12", which that text does not have; it gives 84 as the size of the array.
- `front_docs.py` on `cc/v12-text`: `lines` and `facts` ok. On `cc/fop-text` it fails: the pattern is not in that text, and since `6f4a22e4` the file there is another one, so this change will conflict.
- Both patterns are right for a text with version 20. Whoever merges must take the changed pattern and the text together.

## Findings that do not block

1. **`vectors.json` leaves run parameters out.** 45 of the 100 vectors do not give all that `ENTRY-001` needs (27 lack the late fees and stand-in's limits, 18 the four ceilings), and nothing in the file says what they are then. They are the defaults of the author's constructor. A reader in Rust (`PROOF-1504`) has to guess. Version 12's file gives all. Write them out.
2. **The mark rule** and its unsaid price: above.
3. Decision page: add 25,499.90, 20,999.80 and the condition on 46: above.
4. Design §11: "whose only pairs are 4 under 5" is stale against `cc/year-change-text`; see "Mid-year".
5. `ENTRY-003`, `-037`, `-039`, `-040` and `-041` say of "20 or higher" that slot kinds, codes and changed bytes are those of version 12. Versions 13 to 19 stand under 20 once merged, and bring codes 12 and 13, slot kinds and record kinds. They are true on this branch and false at the join. Say "where only the versions of this tree stand below it", or give them to the join.
6. `ENTRY-014` lets the entry test read byte 38, which it never needs. Harmless.
7. The Python check of VE5 is wider than `ENTRY-046`: it is made at every barrier and on streams that are not well formed, for accounts whose legs agree. Say so in the proof leaf, or the Rust checker will be the weaker of the two.
8. (base) `INV-013` lost a comma ("5 or higher its bytes 32 to 38"). The sentence on draw concerns in `world-design.md` §3 now reads "..., and 20 and 21 those of version 12, and 22 and 23 those of version 20": the first "and" is the base's.

## Mid-year

The text refuses every change into or out of 20 and gives three reasons, which are right. Two remarks against `cc/year-change-text` (`79daa218`):
- That branch now offers 4 to 5 and 5 to 6, so "only pairs are 4 under 5" is out of date.
- Its page on later areas answers "no" for this area, because approvals of the first part have no mark. This text says that the step "could be defined". They agree on what a run does and differ on why. The other text's condition is the stricter one, and I would take its word: a hold that is open at the change would be taken from the card and never come back, and points would start in mid-cycle.

## Reversals and parts

This branch has no version 7, and says so. W01 to W11 stand in a file of their own that calls itself waiting. I worked W07 and W09 by hand against `cc/v7-text` at `de7851bc` and found no contradiction; the commit there of 18:46 (`LIFE-117`, the start of the term) changes none of the eleven by reading. Leaving them to the joined line is right. The file says of itself that **one program and not two** gave its values (`entry_waiting.py`) and that it binds no program. That is honest. The join needs a second program before they become examples, and somebody has to own that task: no requirement line names it.

## What was run

All on the head `b757be3c`, in a copy; the worktree was not touched.

| Run | Result |
|---|---|
| My model on E01 to E35 | 35 examples, 1,312 comparisons, 0 differ, no invariant violated after any record |
| My model on `vectors.json` | 100 of 100 vectors, 13,480 records, 0 differ (after filling in the missing parameters) |
| My model against both author models on random streams of my own | 300 streams, 91,353 records, each stream also with restarts: 0 differences, 0 violations (`model/random_v20.py`) |
| All orders of one approval | 1,092 streams, both author models: 0 differences |
| Author's `examples`, `raised` | 35 of 35 in both models, 1,309 values each; 461 changed values and 335 deleted rows, all noticed |
| `compare 400` from seed 0 | 81,056 records, 18,656 restarts, 0 differences, 0 violations, as the page says |
| `bound`, `year` | 999,990; 1,999,980; 2,549,990 cents; 46, 12 and 184 approvals |
| `planted`, `mutants`, `vectors` | 9 of 9 planted images as stated; 56 rows, 21 marked; 100 vectors, 0 differ |
| `entry_docs.py lines`, `facts`, `mutants`, `planted` | ok; 137 places with 232 numbers and names, each noticed when changed |
| `entry_waiting.py`, `raised` | 11 examples, 149 values, 0 differ; all 149 noticed |
| `entry_world.py` | every number as the text has it; the set itself is B1 |
| `PROOF-1505`, `-1506`, `-1507` in Python | `presented`: 4,229 records, 586 of 1,497 requests claimed. Limits at 0: equal. Without claims (4,138 records, 0 claimed) at the defaults: equal. With claims at the defaults: different, as wanted. Both author models |

**How far the author's two models are independent.** A is a rewritten decision on top of version 12's model A. B lets version 12's model B decide and overrules it afterwards, and it reads what comes back off two pictures of the approvals. For the rules of this version they share no code and little thought. They share their reader (one author) and the streams, which are steered by model A alone. My model is a third reading and found no difference.

**The Rust targets.** Run at `b757be3c` on 31 December, 11:49:40 to 11:53:34, no suspend, none failed: 826 passed and 2 ignored (`--lib`), 234 passed (`proof-core`), 74 passed and 2 ignored (`proof-errors`); the log is `rust-run.txt`. Two places in the crate read documents, as the author's page says: `tests/proof-errors.rs:164` (the proof design) and `tests/proof-core/versions.rs:606` (every line of the world leaf at scale `release` has an ignored test). I found no third. By reading, neither is touched: no line of this branch adds "scale `release`" to the world leaf.

## Plants of my own

40 errors, one at a time (`model/plants_v20.py`): 25 in sentences, 15 in the author's model A. One of the 15 changes nothing on this branch (a second charge for one approval is never accepted), so 39 count.

**In sentences: 5 of 25 noticed.** The checker holds numbers in the prose of the designs and the two world sets. **It holds no requirement line to anything**, and the requirement lines are what a builder codes from. Not noticed, among others:
- `ENTRY-007` and `-009` refusing an amount *at* the ceiling and a sum *equal to* the points; `ENTRY-002` accepting 256 points; `ENTRY-016` for an account that is *not* open; `ENTRY-022` with `n` for `n + 1`; `ENTRY-024` setting the points to 1; `ENTRY-029` without the end of the hold; `ENTRY-032` with another lowest value or the order reversed.
- `OPS-141` with note 8 for 7, and 6 for 7 in the table of engine §13.1. `WORLD-653` with the entry modes exchanged, `WORLD-669` with "raises". `PROOF-1505` and `-1524` with another stream and another count.
- Rows 4 and 5 of design §4 with their causes exchanged; VE1 with 100,000,000; the map of §16 with two ids exchanged; "S" missing for byte 39 in `rules-design.md`; 52 for 46 and 8,000 for 9,000 on the decision page.

The lines are right as they stand; I read all 155 and built from them. But the fix round will change some, and nothing will notice a slip. `cc/fop-text` has just given its checker a part that holds the lines to the models. This branch should take the same.

**In the model: 10 of 14 break an example.** Four do not:

| Error | Who notices | Smallest addition |
|---|---|---|
| A request with 11 does not move `network_next` | 11 of the first 60 streams; **no example** although `ENTRY-022` says it | in E02 or E32, a request with 11 and then a lower number |
| A *repeated* record leg sets the mark | none of the first 60 streams, 2 of 200 | a first record leg without the number, a second one with it (`ENTRY-027`) |
| Hold and posting are held at the stops apart, not as one sum | none of 60, 1 of 200 | at 99,999,999: 1 approved, a record leg of 50.00, then charged 90.00 while the hold is released; the right value is one sum (`ENTRY-032`) |
| Nothing moves for a marked approval that the network gave (6) | **nothing, 200 streams included** | a late decision without a number, its record leg with it, a lower charge: 11,000 left of 10,000 (`ENTRY-029`) |

`model/gaps.py` has the last three as short streams; both author models and mine agree on each. They should become examples.

## Outside sources

| What the text says | The source, in its own words where short | Judgement |
|---|---|---|
| A cardholder owes at most 50 dollars, and nothing when only the number was used | 12 CFR 1026.12(b), comments 12(b)(2)(iii)-1 to -3, eCFR issue of 2026-12-22 | **Confirmed.** "Whole" is honest |
| Typed numbers: no sufficient proof that the card was there | Transaction Processing Rules, 9 June 2026, 3.1.1: does "not provide sufficient proof of Card presence in a fraud-related dispute" | Confirmed |
| Debit brand, typed purchase that proves fraudulent | 3.1.2: "An Issuer is not responsible" when the number was typed. It also permits typing for refunds only | Confirmed; the second half would strengthen the row |
| No card is shown in a purchase without the card | 3.2 | Confirmed |
| Purchases go online, but for some devices and chip purchases up to 200 dollars | 3.3.1. There are **four** exceptions: also certain refunds, and transit first-ride claims, and the offline limit for contactless may be another published amount | Confirmed in substance. **"Every limit here can be tested with the request; no purchase passes unseen below a floor" does not follow**: a chip purchase approved offline is such a purchase. It is proven, so no limit here misses it. Reword |
| A chip card is read by its chip where the terminal can; on a fall back to the stripe several regions' issuers must decline, others may | The first half is 7.6 ("Complete the Transaction using the EMV chip if present"). The second, which is the one that matters here, stands in the issuer's authorization rules, **2.2** ("may decline a Transaction authorization request when technical fallback ... occurs") | Confirmed, but the **second half is cited at the wrong place**: 2.2 is not in the table |
| US stand-in limits at or above the defaults; only debit lower | 2.2.2, US part: "except Debit Mastercard Card Programs ... at or above the Corporation's default limits"; debit may be lower "for all Card-not-present Transactions", and card-present down to 50 dollars and more | Confirmed |
| An approval counts as zero after its term, and the issuer releases the hold; 7 and 30 days | 2.8: "deemed to be zero"; the hold is released "at the latest" then | Confirmed. The release has an "at the latest": an issuer may release earlier, so 7 days is no minimum |
| Floor limits mentioned once in the Security Rules; a high share of typed numbers | Security Rules, Merchant Edition, 4 August 2026: one mention, in merchant registration; "PAN key entry ratio that is above the threshold set by the Acquirer" | Confirmed |
| No text gives an issuer's figure | I found none in the texts on this machine | Silent, as the text says |

"In part" is an honest grade for all rows of the network's rules. I did not read the regional tables of 2.8 that change the 7 and 30 days, and the network's Chargeback Guide is not on this machine. Whether a charge after the end of an approval can be sent back is open, and it decides who bears the late charges.

## The forks, for a payments specialist

1. **Points instead of a sum of money.** Follows the ruling. *A specialist will say:* real issuers count money and number of purchases, for hours or days and not for a statement cycle. The text says it is the house's own. Cheap to change later: one byte, one test.
2. **Points are used by requests that are then declined.** *Will say:* odd, but it is what a velocity counter in front of the decision does. Fine.
3. **The limits do not bind stand-in.** Right in kind: the network's limits are the network's. The number that matters is the sum, 25,499.90 in a cycle.
4. **The amount comes back when a hold ends.** This is the one to put first. *Will say:* a single-use or fixed-amount card is sold as a hard cap, and this version gives that up between approvals. The reply is that it never capped what is billed. An issuer who wants a cap needs the other column of the table on the decision page. Costly to change later: it is in every example of §5.
5. **A request number that was passed is refused.** *Will say:* no issuer declines a purchase for the order of its message numbers. In the card year the number stands for time, and the text says so. This is the house rule with the greatest distance from practice.
6. **New, from B2: should a request that fails the entry test move the window?** If code 11 left `window_next` and `network_next` alone, a stranger could not kill an account with a request above its ceiling. He could still do it with one of a cent, so this closes little. The full remedy is in the numbers themselves, as the front of the path says. My view: state it and leave it.

## What collides at merges

| Branch | New ids taken by both, with different text | Also |
|---|---|---|
| `cc/numbers-text` `35c0a5a0`, same base | 90: `WORLD-645` to `-675`, `PROOF-1480` to `-1525`, `ENGINE-RUN-245` to `-249`, `-SETTLE-095` to `-098`, `-OPS-140` to `-143` | draw concerns 22 and 23, mutation kinds 85 to 90, defective subject D40, proof §19, and the same search pattern in `tokens_docs.py` |
| `cc/pay-text` `2c95f5f4` | 34: `WORLD-645` to `-671`, `RUN-245`, `-246`, `SETTLE-095` to `-098`, `TICK-049` | world property W24, proof §19 |
| `cc/year-change-text` `79daa218` | 6: `RUN-245` to `-249`, `TICK-049` | |
| `cc/v13-text` `c73777bb` | 4: `SETTLE-095` to `-098` | |
| `cc/standin2-text` `f0e62f16` | 4: `SETTLE-095` to `-097`, `TICK-049` | `AUTH` byte 38, codes 12 and 13 against `ENTRY-037` |
| `cc/changes-text` `e416ff03` | 2: `SETTLE-095`, `-096` | |
| `cc/fop-text` `6f4a22e4`, `cc/v7-text` `de7851bc` | none | the first ends code 8, see above |

Between 93 and 121 old lines are reworded by this branch and by each of these, nearly all in their lists of versions. They need a script at the join and not a hand.

## What I did not verify

- The Rust of this version does not exist, so nothing here says whether it fits into the operators' masks in practice. I read `OPS-124` to `-148` against each other and not against `src/`, except where a finding names a file.
- The stand-in, reversal and later branches were compared by ids, by search and by the sentences named above. They were not read whole.
- `PROOF-1491` to `-1525` were read, and where they run `limited` they cannot be tried before B1 is fixed. I tried them neither on `hostile-limited` nor on the six new mutation kinds, beyond the author's own play in `entry_world.py`.
- C1 and C2 were run on the misreadings of the table only, not on all 56.
- The network's Chargeback Guide, the Quick Reference Booklet's limit for contactless, and the regional tables of rule 2.8.

---

## Second look

Head `3282300a`, the three commits after `b757be3c`, 31 December 2026.

### Verdict: MERGE

Code lanes may start from this text once it is joined with the final tokens text, `cc/v12-text` `e80b6235`. From this tree alone they should not, because B3 is closed only there. B1 and B2 are closed. The new rule on request numbers is stated the same way in design, lines, engine and examples, and it needs no change to the engine. My model, changed from the text alone, agrees with everything the author gives.

**The owner has not seen the new rule on request numbers.** It is a working reading and belongs on the list of decisions.

### 1. The rule on numbers out of reach

**(a) What a stranger with the bare number can still do.** The author's three figures are confirmed (`model/lock2.py`, `lock3.py`, `who.py`):

- One request with the last number does nothing.
- One request for every sixteen numbers left ends the account, chip included: 16 for 256 numbers, 128 for 2,048. All of them fit in one hour.
- Sixteen in an hour with the next numbers silence that hour.

Four things make it cheaper or worse than the text says:

- **He need not know where the account stands.** Sending 15, 31, 47 and so on always works, because each lies within reach or below it. 16 and 128 requests ended accounts that had used 0, 10 or 14 numbers.
- **It need not cost a point.** Requests above their ceiling, chip requests without a value and requests with the wrong issuer walk the numbers just as well, with 0 points used. The text says so of the first kind only.
- **"One an hour" is more than he needs.** One request, sixteen ahead, silences the cardholder's next fifteen purchases. One for each sixteen purchases is enough to keep that up: 16 requests left 112 of 128 chip purchases without an answer.
- **The table in design §3.1 mixes two assumptions** (finding N1 below).

The money figures of the first look do not move, since a thief follows the numbers: 9,999.90 dollars in a cycle by points, 19,999.80 across a close, 20,999.80 in 26 approvals with a silent issuer, 25,499.90 in a cycle with stand-in.

**(b) The price for an honest cardholder** (`model/loss.py`; 2,048 requests a year, about 5.6 a day; 61 per cent proven, as in `presented`).

| Loss | Accounts shut out | Purchases dropped as out of reach | Purchases with no answer in all, new rule / old rule |
|---|---|---|---|
| Each request lost by itself, 0.1 to 30 per cent, 200 accounts for each of four rates | 0 | 0 | 0 / 0 |
| One outage of 24 hours, 400 accounts | 0 | 0 | 0 / 0 |
| 48 hours | 13 | 20 | 63 / 45 |
| 96 hours | 139 | 237, at most 7 for one account | 659 / 424 |
| 96 hours, only 10 per cent proven | 348 | 3,250, at most 55 | 3,664 / 424 |
| 96 hours, nothing ever proven | 379 | all later ones | 457,156 / 424 |

- Ordinary loss never reaches the rule. It takes an outage of about three days on one account. A well-formed stream of the card year has no such request at all (W10).
- The cardholder sees neither an approval nor a decline. The first chip purchase is unanswered as well, and after the next settlement step all is normal.
- **The one hard case is an account that never proves anything**, such as a number used only for subscriptions. After one long outage it is dead for the rest of the run. Under the old rule it recovered at the next step. Design §2.4 says "the first one with a proof ends this" and does not say what happens when none comes.

**(c) "No answer, no dead letter" is consistent.** I searched the runtime, engine and proof leaves and found no line that requires every accepted record to end as an egress record or a dead letter.

- The runtime has a fate of its own for this: `NC-CORE-RT-017` `[x]` gives a record on which any operator returns `DROP` the fate `DONE_DROP` and counts it in `records_dropped`. `card.issuer` already does this for every declined, repeated or late request (`OPS-023` `[x]`).
- `REJECT` is open to the first operator only, so the author's reason for not using a dead letter is right.
- **A checker of images cannot tell a dropped request from a lost one**, and `records_dropped` mixes it with every decline. Only a replay of the ingress, or VE9 with the slots before and after the record, can. The text says so in design §2.4 and proof §19.

**(d) A rule that closes more**, as a fork: *an unproven request pays one point for each number it leaps over, and one that is refused moves no number.* A stranger then moves the numbers by at most 100 in a cycle, at the price that honest refused purchases lose their place in the order of numbers and that nothing is protected when points are off.

The author has nearly the same as option 3 of the decision page and question 1 of §17. I would keep the rule as it stands: 100 points still buy six leaps, which silence up to 90 purchases in a cycle. The decision page says of option 3 that ending the account "cannot be done". That is too strong. By the text's own 1,300 numbers a year, a cardholder who needs most of the 2,048 runs out before the year ends.

### 2. The three blocking findings

- **B1 is closed.** `WORLD-651` has `hold_days = 5`. The author's generator gives 4,127 records, 1,682 requests, 198 by thieves and 191 with code 11. My check of W19 finds 0 of 346 clearings late. The other floor counts are as the author lists them. Kind 46 has 318 targets, 20 of them marked, and kind 18 has 1,682, of which 1,037 are unproven. With 150 and 12 applications the chance that `WORLD-678` or `-679` meets none is a few in a million and about one in 100,000.
- **B2 is closed.** Design §3.1 and the decision page now say that the account itself can be ended, with the figures. N1 is what remains.
- **B3 is closed at the join.** `OPS-080` at `e80b6235` reads "Where `R` is 6 to 11". In this tree it still reads "6 or higher" and contradicts `OPS-141`.

### 3. The mark rule

The author's count is right. On my 1,092 orders the text's rule is exact on 444 and wrong on 648; the rule that reads `posted` is exact on 762 and wrong on 330. Order by order (`model/pairs.py`), the `posted` rule is nearer in 318, equal in 774 and farther in none. It leaves too much on the card in 165 orders instead of 324, and never by more than the text's rule does (15 dollars).

**I recommend `posted` as the working reading.** The author's reason against it is that it needs the settlement steps between the two records; a checker with the ingress has them. The change is one condition: `ENTRY-027`, `ENTRY-043`, `OPS-146`, E24, E44 and the vectors. The joining step computes examples again anyway, and after the code lands it would change stored bytes. The text's rule is complete and can be built, so this does not block.

### 4. VE7 to VE9 and the corrected figures

- I wrote the three from design §8 and judged them over 5,938 decision legs, and VE7 over the TICKs, of the 260 streams below: 0 violations. On wrong programs VE9 fires: with no reach at all in 6 of 25 streams, with a reach one too wide in 2 of 25. My versions do not notice a reach one too narrow; E36 does.
- 46, 12 and 184 approvals; 1,600 dollars in an hour; 20,999.80; 25,499.90: all come out of my model and of the author's `year` and `bound`. The condition on the 46 now stands in the same sentence on the decision page.

### 5. Thirty of the 92 lines that rest on reading

Chosen as every third of the author's list, from the second on: `ENTRY-005`, `-043`, `-054`, `-057`, `-064`; `OPS-146`; `TICK-049`; `RUN-246`; `WORLD-645`, `-648`, `-654`, `-657`, `-660`, `-664`, `-668`, `-672`, `-675`; `PROOF-1480`, `-1484`, `-1488`, `-1492`, `-1496`, `-1500`, `-1503`, `-1507`, `-1511`, `-1514`, `-1517`, `-1520`, `-1523`. I found 29 right and one with a gap, `ENTRY-064` (N3).

I also read the six old lines that got more than a version number. All six are right, and the two `[x]` ones say nothing new of versions that have code.

### 6. What was run

Python only, at most two processes, all on 31 December after the suspend.

| Run | Result |
|---|---|
| My model on E01 to E45 | 45 examples, 1,629 comparisons, 0 differ; no invariant violated after any record |
| My model on `vectors.json` | 100 of 100, 12,043 records |
| My model against both author models, with restarts | 260 streams, 82,380 records, 364 requests dropped as out of reach: 0 differences, 0 violations. 60 of the streams were made for long leaps |
| `ENTRY-004`, `-005` (12 against 20) | equal on all 260, once requests out of reach are taken out |
| Author's `lockout`, `year`, `bound`, `entry_world.py` | as his page says |
| Count of lines | 3,342; 168 new; 153 old ones reworded, 63 of them `[x]`; none lost, no marker changed |

`ENTRY-004` and `-005` first failed on some streams. The fault was in my test, which took requests out of the stream and did not look again at what was then out of reach.

**No new Rust run.** No `.rs` file changed. The defect table that `tests/proof-errors.rs` reads is untouched, and no changed world line names the scale `release`. The run at `b757be3c` passed (above).

### Findings that do not block

**N1. The table in design §3.1 answers two different questions.** Its head says that the cardholder goes on "with numbers of his own". Rows 2 and 3 follow that. Rows 4 and 5 (sixteen, and a hundred, with the next numbers) follow E04, where his next number comes after the stranger's. With numbers of his own, chip purchases stay unanswered after that hour as well: the next 15 after sixteen requests, the next 99 after a hundred (`model/who.py`). At 5.6 purchases a day 99 are about 18 days. "Chip, phone and confirmed purchases go on", also on the decision page, is then false for that time. My own table under B2 made the same mistake.
*Smallest change:* say in the head of the table whose numbers they are, correct the two rows, and add half a sentence on the decision page.

**N2. `OPS-011` `[x]` contradicts `OPS-149`.** The first sets `op_scratch[1]` to 2 for every leg with the wrong issuer. The second leaves `op_scratch` unchanged for one out of reach, routed or not. No slot and no answer depends on it.
*Smallest change:* the exception that `AUTH-010` got.

**N3. The TICK half of VE7 is never asked for.** `ENTRY-061` speaks of a data record or a TICK. `ENTRY-064` evaluates it from the slots that a record addresses, and `PROOF-1526` hands over data records only. Yet `PROOF-1527` requires VE7 to VE9 to find "The points never come back", which only a TICK shows.
*Smallest change:* add "and of every account for a TICK" to `ENTRY-064` and `PROOF-1526`.

**N4.** Design §2.4 should name the account that never proves anything (1b), and §3.1 the free and blind walks (1a).

### What the joining step must know

The author's table of places that change with the end of code 8 is right where I checked it. In addition:

1. **Two more ids collide.** The final tokens text uses `WORLD-645` and `WORLD-646` for other lines. This branch has to renumber, as with the branches in "What collides at merges".
2. `TOKEN-036`, `-039`, `-074` and `-075` no longer exist there. Of the new lines here only `ENTRY-015` and `ENTRY-020` name one of them.
3. **After the join a request that fails the keyed check is a dead letter before the network**, so it raises no number. For the reach it counts as a lost one: sixteen such in a row shut an account out just as an outage does. A chip request without a value can then no longer walk the numbers.
4. `WORLD-645` at `e80b6235` settles W11 for a `CREDENTIAL`, for version 12 only, and has to be carried to 20. `WORLD-509` is settled there by the table of exceptions in the head of the world lines (so its inspector writes; I did not read the table), and version 20 needs the same row.
5. If `posted` is taken as the mark rule, change it in the same step.
6. The eleven waiting examples with reversals still have one program and no owner.

### What I did not verify

- No Rust of version 20 exists. That `DROP` from `card.network` behaves as described was read from the runtime's lines, not tried.
- I did not rerun the author's 70 misreadings, his 400 streams or his document checks. Those numbers are his.
- 62 of the 92 lines were not read again in this round.
- Nothing was run against `7d730d73` or `e80b6235`. I compared ids and the lines named here, and did not read those texts whole.
- The loss figures rest on my assumption that purchases fall evenly over the year and are proven independently of each other.
