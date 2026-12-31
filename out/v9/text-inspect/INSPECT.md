# Inspection of the text of rules version 9: merchant refunds

Branch `cc/v9-text`, commits `8836746e..c9e66137`, base `cc/v7-text`, read on 30 December 2026 by an inspector who had not seen the work before. "Page" means the author's `FOR-INSPECTOR.md`.

## Verdict at `c9e66137`: DO NOT MERGE

The fix round `0a0e6de1` has its own verdict, MERGE, at the end of this page (*Second look*).

Three places in the engine and world leaves still say that no rules version above 7 exists (findings 1 to 3). One of them is a requirement line that contradicts a new one. All three are edits of a few words.

The refund rules themselves are sound. The author's two models and mine give the same tables on everything that was run, and every worked example is right. Once the three places are corrected, no second inspection of the rules is needed: `lines_check.py` and a look at the changed lines will do. The lanes for `rules/` and for the oracle, which read `refunds-*.md` alone, meet none of the three.

One defect of the base also applies here: finding 1 of the inspection of version 7 (no requirement line says any more when the term of an approval starts). `cc/v7-text` still stands at `8836746e`, so it is open at version 9 as well. It has to be closed on `cc/v7-text` and brought over, not repaired twice.

## Blocking

**1. Two requirement lines contradict each other about `Rules::of(9)`.**

- Place: `world/world-specs.md`, `WORLD-304` (marked `[x]`) and `WORLD-558` (new).
- What is wrong: `WORLD-304` says that `Rules::of` returns an `Unknown` "for 0, 6 and any number above 7". `WORLD-558` says that it returns a `V9` for 9. `WORLD-304` is not among the 132 changed lines.
- How known: I searched all four specs files for lines that enumerate the accepted versions and read each. This is the only one left behind.
- Smallest change: "for 0, 6, 8 and any number above 9".

**2. The introductions of two specs files leave version 9 out of the scope of their lines.**

- Place: `engine/engine-specs.md`, third paragraph; `world/world-specs.md`, third paragraph.
- What is wrong: the engine file says that `R` is "1, 2, 3, 4, 5 or 7" and that "a line that names no value of `R` holds for all six". It defines `REVERSAL` for a run with `R` 7 only. The world file says that a line that names no version holds for 1, 2, 3, 4, 5 and 7, and it defines payment, limit, reversal and the settings as things of versions up to 7. More than half of its 616 lines name no version. Read as written, none of these lines is required of a version 9 program, and there is no record kind `REVERSAL` in one.
- What softens it: world design §16 says "Everything above holds for it as it does for version 7", and the proof file has such a sentence in its §11. The engine leaf has none.
- Smallest change: put 9 into the lists ("holds for all seven"; "7 or 9" for `REVERSAL`), and give the engine file the sentence that the proof file has.

**3. The list of refusals would refuse every version 9 manifest.**

- Place: `world/world-design.md` line 575, in §6.1.
- What is wrong: the reader refuses "a line of the version 5 additions when `rules_version` is neither 5 nor 7". A version 9 manifest has these lines (§6.1, *Version 5 additions*; `WORLD-425`, `WORLD-426`). The bullets for versions 2, 3, 4 and 7 around it were changed, this one was not.
- Smallest change: "is none of 5, 7 and 9, and the lack of one when it is".

## Not blocking

**4. A wrong program passes every example and every invariant.** I planted this in the author's model A: refunds without a link also use up what a purchase has left, so a later refund that names the purchase gets too small a new part. No example shows it and no invariant sees it. It showed on 5 of 30 of the author's streams and in 9 of the 120 vectors. The text is clear (`T` counts the refunds that name the approval). A new part that is too small asks for less than is due, so a fee is lost. Change: one more example (a new purchase, an unnamed refund, then a refund that names the purchase), and a row in design §9.

**5. The table of wrong programs in design §9 is not complete.** Besides the one of finding 4, "refunds are credited after the closed days of the step" and "the new part is taken before the old one is looked at" pass every invariant. The first is caught by RF12, RF15, RF26 and RF27, the second by RF17 to RF19, RF21, RF44 and RF48. The author's own run (`misreadings 30`) ends with 14 that no invariant rejects; design §9 has ten of them. The four others are "`AFTER_TEST` from the day of the refund", "the zero bytes of the payload are not read", "another account's purchase can be named" and "a refund beyond the last place takes one of the next account"; RF26 and RX1 catch them. Change: add the rows, or begin with "among them".

**6. What RX1 does not try.** Each of these errors passes all 62 examples:

| Planted error | Author's streams that show it |
|---|---|
| A refund stamped exactly `END_NS` is accepted | 0 of 40 |
| The timestamp has no lower bound | 0 of 40 |
| A refund stamped before `START_NS`, on the day before the range, is refused | 2 of 40 |
| `secondary_value` is not looked at | 9 of 40 |
| Bit 0 of `record_flags` is not looked at | 9 of 40 |
| The greatest amount, 99,999,999, is refused | 8 of 40 |
| A refund whose `issuer` is not that of the account is refused | 0 of 30 |
| Crediting ends at the first unused refund number | 10 of 30 |
| `OVER_REFUNDED` counts only the refunds of the same cycle | 7 of 30 |
| `OVER_REFUNDED` is also set on the earlier refunds of the purchase | 12 of 30 |

The lines require the right behaviour in each case. The 120 vectors catch all but three: the stamp of exactly `END_NS`, the missing lower bound and the foreign issuer, which nothing catches. The invariants catch the wrong marks, the ended crediting and the two errors that refuse a good record (time and greatest amount). They are silent on `secondary_value` and `record_flags`. Change: a few rows in RX1, two of them accepted records with the bounds of amount and time and a foreign issuer, and one example that leaves a number out.

**7. What interest needs of this area does not say how it meets version 8's late steps.** Version 8 takes the purchases that a late step posts out of the days before that step (its `u`). Need 2 of design §11 takes the new parts of refunds off the same sum. If a purchase and its refund stand in one step that closes several days, both are subtracted: with 30,000 owed, a purchase of 20,000 and its refund of 20,000, each closed day counts 10,000 instead of 30,000. None of the ten pair examples has this case. Change: say in need 1 or 2 that new parts are first taken off `u`, and add the case as an eleventh pair example. This belongs to the merge with version 8.

**8. What the next areas are told is not enough for two of them.**

- *Chargebacks:* the allotment asks for one figure for what is left of a purchase. Design §11 does not have the area at all. The figure can be derived (`posted` less the sum of `refund_amount` over the refunds that name the approval, never below 0), but whether waiting refunds count, and that unnamed refunds are not in it, is not said. The table in `rules-design.md` §12 gives REFUND `28..32` to disputes; the allotment gives it to chargebacks.
- *A second rate:* the text does not say which of two balances an old part, an excess or an unnamed refund gives back.
- *Disputes:* "the refund goes first" is precise enough to build on.
- *Payout and take-back:* "V2 to V4 need a term" is right. For a take-back it is not said whether `new_part` of the later refunds is worked out again after one of them is withdrawn.
- *Acquirers:* the 48 zero payload bytes are named; enough.

**9. Sentences of the world design that contradict changed lines.** Line 33, "Six rules versions" and its list, lacks version 9 and the set `refunds`. Line 1345, "They are drawn from in version 7 worlds only", and line 1362, "The reader refuses the eight at another version" and "`to_bytes` writes them at version 7 alone", contradict `WORLD-506` and `WORLD-510`, which now say 7 or 9. §16.5 says that every other kind makes the same bytes at versions 7 and 9; `WORLD-604` also excepts `wrong_slot_kind` and `slot_out_of_plan`, rightly.

**10. Sentences in other places.**

- `rules-design.md` line 671: VP1 to VP8 are not evaluated "in a run with `R <= 5`". True, but the line before it says 8 for VR1 to VR8; the two were not brought together.
- `ENGINE-TICK-022` speaks of a hand-made table with a `minimum_due` of 2,500 and does not give the `new_balance`. It was rightly ended at version 8, because at version 9 a statement with a `new_balance` of 0 asks for nothing. `ENGINE-TICK-026` and `ENGINE-TICK-027` (both `[x]`, "3 or higher") speak of the same kind of table with the same gap and were not touched. Read strictly they demand a fee at version 9 where `REFUND-047` and `-048` demand none or a smaller one. The Rust tests set 30,000 and 700,000 and would pass, but for the case of `ENGINE-TICK-027` with the greatest `minimum_due`, 4,294,967,295, over 700,000: there too the fee stays 65,535. Change: end both lines at 8 and give version 9 its own, or add "and a `new_balance` not below it" to the first and "at least 65,536" to the second.
- `ENGINE-RUN-004` lists the run parameters that no option may carry. `F` is not in it.
- Design §12 says of rule 3.14.1 "by chip, or by magnetic stripe". The table there lets only a magnetic stripe purchase of the dual message kind go without an authorization.
- Two silences of the first review are still open: whether a payment can be returned after a refund, and that a fee or interest given back by the issuer is no refund here. The second follows from the word "merchant" in design §2; the first is nowhere.
- `WIRE-084`, `WIRE-085` and `WIRE-115` name the kinds of record without `REVERSAL` and `REFUND`; `REFUND-016` says what holds for refunds.
- The page says that draw concern 16 collides with version 8. Version 8 uses 17 and 18. Number 16 collides with version 6.

**11. No script reads the requirement lines, the world leaf or the engine leaf.** Of 27 errors that I planted in the text, 3 were noticed (see below). The author's prose check is good for what it covers: the tables of the examples, the numbers in the examples' sentences, the equations, and three tables. It does not read outcomes stated in words, the head of the examples file, the option table of the decision, proof design §18.1, §18.3 and §18.6, or any number in a requirement line. These rest on reading. I read them and found them right, except where this page says otherwise.

## What I ran, with my numbers

**My own model**, written from the text before I opened the author's models. It extends the inspection model of version 7 (`out/v7/text-inspect/model/`), which itself covers versions 1 to 5 and 7.

| Run | Result |
|---|---|
| The 62 worked examples, also with a restart at every barrier | 62 of 62; 2,503 values; 0 differences |
| The two known records (`REFUND-018`, `-019`) | both checksums right |
| The 120 vectors | 120 of 120 equal in every slot and in the three hashes; 113,052 records |
| 1,195 random streams of my own generator against both of the author's models | 278,032 records, 98,110 barriers: 0 differences, 0 violated invariants. Restarts at every barrier change nothing. 3,334 due tests, 229 late fees, 200 due tests that a refund decided |
| In the same streams: `REFUND-004` and `-005` | versions 7 and 9 differ in the two fields of a posting and in nothing else, over refund records with `F` 0 as well |
| The 47 examples of version 7 through my model at version 7 | 47 of 47, 2,000 values |

A second, earlier run of 100 streams (seeds 0 to 59 without, 5000 to 5039 with the author's models) had no difference either.

**The examples of the versions before, through the new models of the author:** versions 4 and 5, 47 of 47, 2,148 values; version 7, 47 of 47, 2,789 values. Nothing moved.

**The author's commands, repeated in a copy:**

| Command | Result |
|---|---|
| `refunds_check.py examples` | 62 of 62, 2,417 values in each model, as the page says |
| `refunds_check.py raised` | 1,821 numbers raised by one, 0 not noticed |
| `refunds_check.py dropped` | 445 rows, 0 not noticed |
| `refunds_check.py planted` | 10 of 10 images report their invariant alone; 4 wrong tables pass, as the design says |
| `refunds_check.py vectors` | 120 vectors, 0 differences |
| `refunds_prose.py` | all six checks right; 333 numbers raised, 0 not noticed |
| `refunds_interest.py` | 10 examples, 168 values, 0 wrong |
| `refunds_world.py` | the set `parts` at version 9 without refunds has the bytes of version 7 (8,210 records). The set `refunds`: 8,966 records, 1,218 refunds, at most 58 for one account, 144 due tests; the scarcest rows of the floor are 2 and 3; W23, W24 and the invariants hold; both models agree. As the page says |
| `refunds_world.py attacks` | eleven kinds, three targets each: each breaks what the table of world design §16.5 names of W23 and W24, in some cases W23 or W24 as well (kinds 69 to 71, 74 and 76), which `WORLD-617` allows. The dead letters, the marks, the equal slots of 69 and 70, the lower balance of 71 and 72 and the waiting refund of 79 are as described |
| `refunds_check.py compare 100 400` (other streams than the page's) | 125 streams, 42,984 records, 8,371 barriers, 1,380 restarts: 0 differences, 0 violated invariants |
| `refunds_check.py misreadings 30`, in two shares | 46 of 46 show on a stream and break an example, in one run at the head. 14 of them pass every invariant on the streams that show them |

**How independent the author's two models are.** Model A applies the lines one by one. Model B keeps two pots for each purchase, takes back version 7's dead letter for a good refund, credits refunds before payments and rewrites the printed minimum for the time of the test. These are two different ways to say the same rule, as the page claims. They share the author, the reader of the examples, the streams, the judge, and the invariants with their bookkeeping. The formula for the new part in B is the one of A written differently. My model shares none of this.

**The ten pair examples** (`refunds-interest-examples.md`): all ten hold, 168 values, over version 8's own model A at `0b46ff5a` joined with version 9's model A. Leaving out "what is left" is shown by RI1, RI3, RI4, RI5, RI7, RI9 and RI10, leaving out the new parts by RI2 and RI8. RI6 shows neither. For the case that none of them has see finding 7.

**Requirement lines, by script:** 2,762 before, 2,998 now, 236 new, each marked `[ ]`; no id twice, none lost, no marker changed. 132 old lines changed (74 `[x]`, 58 `[ ]`), and the page's list of 132 equals the diff. No id is cited that does not exist. No card network is named in a specs file.

**The two rare misreadings.** I took both from the author's list and ran them over 950 streams of my own generator. "A refund of the last window before the due day comes too late" shows on 114 of them (the author's streams: first at seed 524, which I confirmed), and RF15, RF26 and RF27 catch it. "The late fee is bounded by the printed minimum" shows on 8 of 950 (the author's: first at seed 124, confirmed), and RF3, RF6, RF10, RF21, RF39 and RF50 catch it. So both are safe without any stream. The first is rare in the author's streams and not in mine, which put refunds into that window on purpose.

**Own errors: 34 in the author's model A and 27 in the text.**

- *In the model.* 22 of 34 break an example. The other 12 are those of findings 4 and 6 and one that changes nothing (naming the first REFUND slot as the purchase is refused by the account check in any case). Of the 11, the author's 120 vectors catch eight. **Three were noticed by nothing**, neither example, nor vector, nor 30 to 40 streams, nor invariant: a stamp of exactly `END_NS` accepted, no lower bound of the time, a foreign `issuer` refused.
- *In the text.* Three were noticed: a mutant with an example that does not show it, a wrong right value in the table of planted images, the time of a record in an example. 24 were not: four in `refunds-specs.md` (the greatest amount, the floor of the balance, a known checksum, an offset), one in `engine-specs.md`, three in design §3 and §7.5 (one turned an outcome round), three in the decision, four in proof design §18, four in world design §16, four in the head and the sentences of the examples, one version number in the pair examples.

**Rust.** **The run is waiting for the machine lock; the three targets are built at the head (`--no-run`, no error).** Two tests read a design document, `tests/proof-errors.rs:164` (the table of proof design §6.6) and `tests/proof-core/versions.rs:606` (the lines of `world-specs.md` that name scale `release`). The author's list of these two is complete. The branch changes no `.rs` and no `.toml` file, so no other target can behave differently.

*Places in the Rust code that version 9 will change:* the author's list is right. I add the matches over every slot kind, which stop compiling when `SlotKind` has a sixth value: `tests/wire.rs:1363`, `tests/settle.rs:1666`, `tests/settle/fees.rs:1144`, `tests/settle/payments.rs:820`, `src/wire/plan.rs:117` and `:390`, `src/wire/layout.rs:667`; the matches over `SlotId` in `src/proof/compare.rs:287` and `tests/wire.rs:649`; and `oracle/src/state_tests.rs:859` beside line 850.

## The hard places, in figures

All cases: fees 3,000 and 4,100, statement cut on 2 January with 60,000 (unless given), due on 24 January, nothing paid unless said. The three columns are the late fee; a fee always comes with the past-due mark.

| Account | The text | A refund counts as a payment | A refund changes nothing |
|---|---|---|---|
| Everything on the statement comes back | 0 | 0 | 2,500 |
| 58,000 of it comes back | 2,000 | 0 | 2,500 |
| 30,000 of it comes back | 2,500 | 0 | 2,500 |
| 2,500 of it comes back | 2,500 | 0 | 2,500 |
| 70,000 comes back for 60,000 | 0, in credit by 10,000 | 0 | 2,500 |
| A new purchase of 60,000 comes back | 2,500 | 0 | 2,500 |
| The same without a link | 0, 60,000 still owed | 0 | 2,500 |
| Everything old comes back, a new purchase of 10,000 is kept | 0 | 0 | 2,500 |
| Statement 2,000; 1,500 comes back, 500 is paid | 0 | 0 | 2,000 |
| Paid in full, then returned | 0 | 0 | 0 |
| New purchase returned with 500 shipping, statement 2,500 | 2,000 | 0 | 2,500 |
| Everything comes back, credited on the day after the due day | 2,500 | 2,500 | 2,500 |
| The same, credited in the last window of the due day | 0 | 0 | 2,500 |

- **Case H8 rebuilt** (first parcel 12,000 on the statement, second parcel 18,000 after it, 12,000 refunded): newest first charges 2,500 and marks the account, although everything on the statement has gone back; the text charges nothing. The author was right to overturn the draft.
- **Attack on "oldest first".** Returning the second parcel passes over a due day with 12,000 owed (RF18). It works once: the parcel that is kept stands on the next statement, and it cannot be given back again as the oldest. A small refund for a large order does the same: 20,000 of an order with 12,000 on the statement charges nothing.
- **Buying and returning, every month.** With a link the text charges 2,500, 3,125, 3,781 and 4,100, exactly as if there were no refunds. "Counts as a payment" charges nothing for ever. Without a link the text charges nothing for ever as well; the design says so (RF45), and the debt stays on every statement.
- **Another corner of oldest first.** A first parcel that was paid for long ago and a second one that is returned: the refund comes off a statement that never had anything to do with the order, by 12,000. The design has the general form of this (§7.5, RF23), not the split order.
- **Order in one step.** Payment and refund in either order, and two refunds in either order of arrival, give the same table. A refund at 00:00 after the due day is marked `AFTER_TEST` and the fee stands. With the TICKs from 23 to 27 January missing, a refund on either side of the due day counts, as a payment does.
- **A refund before its purchase, for a reversed, an expired or an unknown one, and one that comes twice:** each has one stated outcome, and mine was the same as the author's. The mark stays when the purchase posts later (`REFUND-045`, RF28).
- **In credit.** 99,999 in credit over six statements and more: minimum 0, no fee, the credit is carried, a purchase uses it up, and a refund meanwhile keeps its new part.

## Where the text was silent or double

I met no place where the rules leaf did not tell my model what to do. Double: findings 1 to 3 and 9. Of the 14 silences that the first review listed, twelve are now settled or stated: a refund beyond the last place, the rates, a fee with nothing owed, the excess, which part is first, the mark, a dispute of the same purchase, the merchant number, what the cardholder is told, the text of the statement, cardholders who pay by the statement, and the spill-over for interest. The two that are left are in finding 10.

## The outside sources

| Statement of the design | Result |
|---|---|
| 1026.12(e)(1), (2) and comment 12(e)(2)-1; 1026.11(a); 1026.7(b)(3) with comments; 1026.13(a)(4); comment 52(b)(2)(i)-1 | confirmed, read as text |
| Transaction Processing Rules 2.11, 2.13, 2.13.1, 2.13.2, 3.3.1, 3.14, 3.15 | confirmed, read as text. Not mentioned: an exception in 2.13.1 for aggregated contactless transit and an identifier in force since 17 April 2026; the 15 days in 3.15 before a chargeback |
| 1026.13(e)(1), cited by the decision for related charges | confirmed |
| 1026.52(b)(2)(ii), one fee for one event; 1026.5(b)(2) | not cited by the new text and not touched by it: a due test charges at most one fee, and no date moves |
| 3.14.1, "by chip, or by magnetic stripe" | inexact, finding 10 |
| Switch Rules 5.4.14; Chargebacks Made Simple 6.1 | confirmed; the design says rightly that the first is a sentence without a verb |
| No source says whether a refund counts toward the minimum | confirmed for everything I read |

**The announcement of a refund** is left out as decided. Design §12.1 names both rules, 2.13.1 and 3.3.1, and says that there is no request, no answer and no pending refund. It claims nothing of them. The decision page says the same without the numbers of the rules.

## The forks

1. **Oldest charge first.** Follows the rulings and the draft's own ground (a tie goes to the cardholder). Reversing costs one formula and every recorded late fee around such a refund. A builder will most likely forget that earlier refunds of the purchase have used up the old part (RF19, RF44 show it). A specialist will ask why the message does not say which parcel it was; with the link identifier of October 2025 it may.
2. **A refund without a link lowers the minimum.** Consistent with fork 1. A specialist's objection: with the link missing every month nobody ever pays a minimum. The design says so. The invented rate of 100 in 1,000 is probably high.
3. **No payment, but it lowers what is asked for.** This is the one for a specialist, as the page says. The help pages that are the only source state the first half; the second half is the project's own reading, and the design says that too. The usual practice may well be the third column above, bounded by what the account owes. The text never charges more than that column, and less where what is left of the statement falls below the minimum. Reversing is cheap in bytes and dear in results.
4. **A fee charged before the refund stays.** Follows from the closed test. The cheaper one to reverse, since a later version can add a credit.
5. **Credited in full and marked.** Right against 1026.12(e)(2). The objection will be fraud: a merchant can send any amount.
6. **A fixed number of places.** The departure from 1026.12(e)(2) is stated in design §12.1, in the decision and in the claims of the proof leaf, and the start check makes it rare. Reversing means another table.
7. **Invented rates.** Said to be invented wherever they stand.

The invariants pass over the wrong programs of design §9 as it says, and each is caught by the example named there. Findings 4 and 5 add three.

## What will collide at the merges

**Against version 8 (`cc/v8-text` at `0b46ff5a`).** 119 ids are used by both: `ENGINE-OPS` 090 to 094, `ENGINE-TICK` 044 to 047, `ENGINE-SETTLE` 095 to 097, `ENGINE-RUN` 236 to 239, `PROOF` 1374 to 1426, `WORLD` 554 to 603. 117 old lines are reworded on both branches. If version 9 moves:

| Range | Version 9 now | Shift | After version 8 | After versions 6, 7 and 8 in this order |
|---|---|---|---|---|
| `ENGINE-OPS` | 090 to 094 | +7 | 097 to 101 | 118 to 122 |
| `ENGINE-TICK` | 044 to 047 | +9 | 053 to 056 | 060 to 063 |
| `ENGINE-SETTLE` | 095 to 100 | +3 | 098 to 103 | 102 to 107 |
| `ENGINE-RUN` | 236 to 243 | +4 | 240 to 247 | 247 to 254 |
| `PROOF` | 1374 to 1429 | +53 | 1427 to 1482 | 1487 to 1542 |
| `WORLD` | 549 to 623 | +55 | 604 to 678 | 678 to 752 |
| `RULES-REFUND` | 001 to 082 | 0 | 001 to 082 | 001 to 082 |
| Sections: engine, world, proof design, proof specs | 12, 16, 18, 11 | +1 | 13, 17, 19, 12 | one more for each |
| Stream properties | W23, W24 | +1 | W24, W25 | W25, W26 |
| Mutation kinds | 69 to 79 | +4 | 73 to 83 | 84 to 94 |
| Draw concern | 16 | — | free of version 8 | taken by version 6; needs a new number |
| Rank in the total order | 8 | +1 when version 6 is there | — | 9 |

**Against version 6 (`cc/v6-text` at `0228d4dd`, on the older base `c73a4fde`).** Used by both: `ENGINE-OPS` 090 to 094, `ENGINE-TICK` 044 and 045, `PROOF` 1374 to 1377, draw concern 16. 85 old lines are reworded on both. Version 6 keeps its numbers and version 7 moves first, by 21 (`OPS`), 7 (`RUN`), 4 (`SETTLE`), 7 (`TICK`), 60 (`PROOF`) and 74 (`WORLD`). The last column above counts all three.

Tables with the text of every line that is reworded on both sides are in `model/both_v8.json` and `model/both_v6.json`.

**Sentences that become untrue once version 8 exists.** Where both "8 or higher" and "9 or higher" would hold, one of the two has to give way or take in the other:

- *The range of the balance:* `REFUND-024` lowers the floor, `INTEREST-018` raises the ceiling. *The order of a step:* `REFUND-034` and `INTEREST-019`. *The bytes a record or a TICK may change:* `REFUND-028`, `-054`, `-056` and `INTEREST-012`, `-039`, `-040`. *Free bytes:* `INTEREST-068` asks for zero in APPROVAL `32..47` and `51`.
- *Money:* `INTEREST-021` adds the purchases of a cycle and needs the new parts; `INTEREST-032`, `-035` and `-036` use `new_balance` where "what is left" is meant; `INTEREST-075` counts days again and knows no refund; `REFUND-059` and `PROOF-1408` explain a balance without interest.
- *Invariants:* `REFUND-062` to `-067` and `INTEREST-066` to `-070` each give V2, V3, V13 and V20 their own form "as at `R = 7`"; `REFUND-078` and `INTEREST-077` list what a checker judges.
- *Comparisons with version 7:* `REFUND-004`, `-005`, `ENGINE-OPS-091`, `ENGINE-TICK-045`, `ENGINE-RUN-240`, `-241`, `PROOF-1409`, `WORLD-565`, `-604`.
- *Everything that says there is no 8:* `ENGINE-RUN-239` in part, `-242`, `-243`, `PROOF-1382`, `-1383`, `WORLD-553`, `-558`, `-603`; the rows for 6 and 8 in RX4 and RX6; "No rules have the number 6 or 8"; engine design §12, "a manifest that names 6 or 8 is refused"; proof design §18, "every command refuses the versions 6 and 8"; "Version 9 is version 7 with refunds" in the design; every list "1, 2, 3, 4, 5, 7 and 9".
- *Bounds:* old lines that version 9 ends at 8 and version 8 ends at 7.

**Once version 6 exists:** `REFUND-017` (kind 7, `ADVICE`, is missing in its list), `REFUND-023` (bit 2 of `legs` belongs to version 6), `ENGINE-RUN-239` (code 7), and the lists and refusals that name 6 above.

**What was allotted.** The text takes what was given to it and leaves free what it had to: on the REFUND slot bytes 1 to 3, 20 to 47, 51 and 60 to 63. Only the owner named for `28..32` is wrong (finding 8).

The decision page reads cold and tells no history. The changes to shared files are on the page's list and are needed.

## Not verified

- The three Rust targets have not run yet; they wait for the machine lock.
- The help pages of the two issuers were not opened. They are the only source for "a refund is no payment"; reading them would confirm the quotation.
- Whether issuers tell a returned new purchase from an old one in the due test. Only an agreement or a specialist can say.
- The size of the seven invented rates.
- The mutation kinds as a generator in Rust would make them; the Python script has a fixed draw for each.

My model and scripts are in `model/`; its `README` says how to run them.


## Second look

The fix round, `c9e66137..0a0e6de1`, read on 30 and 31 December 2026. The sections above describe the text before it.

### Verdict: MERGE

All three blocking findings are closed, and I found no new contradiction. One sentence of design §11, on disputes, has to change (RD3, below). No line and no value of version 9 depends on it, so it can be changed before the merge or, at the latest, when version 11 joins. Finding 1 of version 7's inspection (no line says when the term of an approval starts) is still open on this branch, as before, and has to come from the base.

### 1. The blocking findings

| Finding | State |
|---|---|
| 1, `WORLD-304` | Closed. "None of 1 to 5, 7 and 9" agrees with `WORLD-558`, and a set is easier to join with other versions than a bound |
| 2, the two introductions | Closed. 9 is in every list. A line without a version now holds at 9 in both files, and `REVERSAL`, `REFUND` and `F` are defined |
| 3, world design §6.1 | Closed |

**The search again.** I searched all leaves by script for lists of versions, bounds at 7 and "is 7", and read every hit that does not name 9. No place is left that leaves 9 out by mistake. The hits that remain speak of version 7 alone and have a counterpart for 9, compare 5 with 7, or stand in the rules designs, where "version 7" means `R >= 7` (`rules-design.md` §1). The author's four further finds are right. `WORLD-624` agrees with `WORLD-592` to `-598`. `ENGINE-TICK-048` and `-049` follow from `REFUND-046` and `-048`.

### 2. The two refusals

- **Finding 5: accepted.** I was wrong about "credited after the closed days". It is silent on RF12, RF26 and RF27, but on RF15 it violates VR4 and VR5 (run again). "The new part before the old one" is the first row of the table under another name.
- **Finding 10, `WIRE-084`, `-085`, `-115`: accepted.** The case would be a `REFUND` with an unknown `merchant`, `mcc` or a foreign `issuer`. `REFUND-016` accepts it in so many words, and RF59 shows the issuer. The account comes from the slot (`REFUND-009`). No reader is left without a line.

### 3. The named figure, `REFUND-083`

It is one rule in one place: the line, with design §7.7 as its explanation. Nothing else in the text states it differently.

- **Values.** I computed it from the bytes of my own table. All seven rows of §7.7 are right. On 101 streams 21,520 figures equal those of both models of the author; in 1,454 of them more had come back than was posted.
- **Against `DISP-142`** (`cc/v11-text` at `d68ac8cf`): they agree. Both take today's `posted`, credited refunds only, and stop at 0. Stopping twice changes nothing: `max(0, max(0, posted − T) − D) = max(0, posted − T − D)`, with `D` the dispute credits. The surplus follows from the figure as well: it is `max(0, D − left after refunds)`.
- **At the join:** `DISP-142` should cite `REFUND-083` for its refund term instead of describing it again ("credited for it" does not say what happens to an unnamed refund; `REFUND-083` does).

### 4. RD3: 80,000 is right

Posted 100,000 and 50,000; 30,000 of the 100,000 are claimed; 40,000 come back.

| Order | Working | Result |
|---|---|---|
| Claim open, refund credited | 60,000 are left of the purchase, more than the claim, so all of the claim comes off: `150,000 − 40,000 − 30,000` | S0 asks for 80,000 |
| Refund first, then upheld | 60,000 are left, 30,000 are credited | balance 80,000 |
| Upheld first, then the refund | `30,000 + 40,000 − 100,000` is below 0: no surplus, nothing is taken back | balance 80,000 |

110,000 is what the lesser rule leaves. It would ask, while the claim is open, for 30,000 that are in dispute. The disputes inspector came to 80,000 by his own working.

**The sentence to change** is the second point under *Disputes* in design §11 (line 337): "the refund goes first, and only the rest of the disputed amount comes off as well". It should say: "the refund goes first, and of the disputed amount no more comes off beside it than what the statement still charges for the purchase". The section does not print 110,000; the figure follows from this sentence.

### 5. What I ran at the new head

| Run | Result |
|---|---|
| My model over the 67 examples, also with a restart at every barrier | 67 of 67, 2,737 values, 0 differences |
| My model on the 130 vectors | 130 equal, 122,620 records |
| 101 new streams of mine against both models | 23,920 records, 8,268 barriers, 297 due tests, 23 fees, 18 decided by a refund: 0 differences, 0 violations. 200 were asked for; I stopped here to save usage |
| `lines_check.py` | 2,762 before, 3,002 now, 240 new, 138 reworded as listed; no id twice, lost or undefined; every new line cited |
| Examples of versions 4 and 5, and of 7, through the new models | 47 of 47 (2,148 values) and 47 of 47 (2,789), both models |
| `refunds_world.py` and `refunds_world.py attacks` | both outputs equal to those at `c9e66137`, line by line |
| `examples`, `dropped`, `planted`, `vectors`, `refunds_prose.py`, `refunds_interest.py` | 67 of 67 (2,637 values); 485 rows, 0 not noticed; 10 of 10 and 4 that pass; 130, 0 differences; all seven checks right, 392 numbers, 0 not noticed; 12 examples, 208 values, 0 wrong |
| The 13 new misreadings over the examples | each is caught by the example that proof design §18.7 names |
| The pair examples over version 8's own model | 12 of 12, 208 values. RI11 and RI12 show a program that takes fresh money off twice |

### 6. Two small points, not blocking

- **Need 7 of §11 and a cut in the same step.** If a late step posts a purchase, credits its refund, cuts a statement and closes further days, those days belong to the next cycle. The purchase and its refund belong to the one before. `refunds_interest.py` looks up the refunds by the running cycle and misses this one. My case: 60,000 unpaid since 1 January, no TICK from 1 to 4 February, a purchase of 20,000 and its refund on 3 February. The script has 1,753,940 cent-days in the next cycle, right is 1,793,940, as without the two: 40 cents too little. My pair script had the same gap. Change: "the new parts credited in the cycle of the posting, also for days behind a cut". It is for the merge with version 8.
- **`decisions/refunds.md`, *Where Another Reading Is Open*:** "An account whose refunds never carry a link never has to pay a minimum" holds only if the refunds cover what is left of each statement. Add that.

### 7. Rust, and what is not verified

- **The three Rust targets have still not run.** My run has waited for the machine lock since 30 December, 17:23. Its clone now stands at `0a0e6de1`. The round changes no `.rs` or `.toml` file, no line of `world-specs.md` that names scale `release` and nothing in proof design §6.6, the two passages that tests read. The verdict does not wait for it. The result will be in `/tmp/claude-1000/s/932045526554/scratchpad/v9insp.q87z/rust.log`, which ends with "done"; after that the folder `rustclone` beside it (1.7 GB) can go.
- `raised` and `misreadings` over the streams were not repeated at the new head.
- No program joins versions 9 and 11. RD3 is worked by hand.
