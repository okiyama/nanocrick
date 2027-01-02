# Call 44, Part 2: the corrections of step 19's reader

Three commits on top of `76e6a964`, in the clone `/home/julian/projects/cy-scratch/part2.Mq5V/c`, branch `cc/line` (its copy `c2` beside it holds the same three): **`ed28d56a`**, **`c96d3c0a`**, **`11bcd1bf`**. Documents, one example, one planted misreading in each joined model, and `gym/card-year/BREAKS.md`. No Rust file, no new requirement number, no byte, no marker changed. Not pushed; nothing of Part 1 touched.

**Words.** "The text" is the text of version 19 as renumbered for the line, `9c187223`, the second parent of the merge `495191fe`; "the line" is the first parent, `e2607b14`; their base is `ef6f246f`. "The reader" is the fresh reader of step 19 (`19-READER.md`); "finding n" is his. A *chain* is an old line with the lines that take its place at later versions. Short ids stand for `NC-GYM-CARD-…` and `NC-GYM-CARD-RULES-…`. Amounts are cents. How I know is given each time: *read*, *by script*, *by hand*, *played* (on both joined models unless it says otherwise).

## In short

1. Every correction of points 5 and 6 is made, with the words of the text where the text had them (section 1).
2. **Point 8 found two losses that the reader's page does not have** (section 2): `WORLD-109`, the line by which `world::check` reports every broken property, lost W39 (B-146); and `ENGINE-OPS-354`, written "17 to 19" before version 19 was on the line, holds at 19 beside `ENGINE-OPS-392` and gives a request from the wrong bank to the issuer (B-143: a request of 10,000 approved where code 4 is right, in a program built from that line; no model reads engine lines). Both corrected. 63 listed lines read: 7 are losses, 33 explained, 23 right; the eighth loss, `ENGINE-OPS-354`, was found by following a chain.
3. `WORLD-905` (does the bank follow when an edit changes a request's merchant): **not decided by text or design.** The reading that leaves the bank is written, with the open point in `world-design.md` §13, item 4, and B-144 open (section 1).
4. BQ9 is the example for a take-back booked to the purchase's bank. Worked by hand first; both models gave every one of its 31 values at the first play. The plant is in both models' lists and is noticed by BQ9 and by no other example of the page (section 3).
5. Choice 5 of step 19: the figure 0 stands in no file of the repository, only in `steps/19.md`. The decisions table of `acquirers-design.md` now has the choice with the other reading and its price, 10,000 (played on a copy of model A). The sentence for the owner is in section 4.
6. `BREAKS.md`: **B-139 to B-146**; B-119 rewritten for five streams. The next free number is **B-147**.
7. Two `[x]` lines are reworded (their markers stay): `ENGINE-RUN-004` gains `Q`, `WORLD-109` gains W39. Both are lists that the join has widened at earlier steps under the same marker.

## 1. Points 5 and 6

| Line or place | Was at `76e6a964` | Now | Source of the words |
|---|---|---|---|
| `ENGINE-OPS-151` | "Where `R` is 9 or higher" | "9 to 18" | the text |
| `ENGINE-OPS-153` | "Where `R` is 9 or higher" | "9 to 18" | the text |
| `WORLD-609` | "and all others 0." | "…, bytes 36 and 37 excepted where the rules version is 19 or higher." | the text |
| `WORLD-667` | no version | "Where the base stream has rules version 18 or lower, when…" | the text |
| `FRONT-039` | reserved 36 to 43 from 13 on | "…and where it is 19 or higher 36 to 39 and 42 to 43, with 40 to 41 the field of `ACQUIRER-020`" | mine, after `REFUND-022` |
| `WORLD-869` | zero in payload bytes `18..64` | "…, bytes 36 and 37 excepted where the rules version is 19 or higher" | mine, the words of `WORLD-774` |
| `engine-design.md` §23.4 | no word on the zero check | a bullet *Payload*: `reserved_is_zero()` leaves payload bytes 36 and 37 out for the five kinds that carry a bank | mine, after §11.4 and `ENGINE-OPS-391` |
| `PROOF-1454` | 7 to 12, 14, 15, 17, 20, 21 | 16, 18 and 19 added | the text had 19; 16 and 18 by `WORLD-597`, which has all fifteen versions. 13 has a line of its own, `PROOF-1884` |
| `WORLD-905`, kind 100 | names the merchant and the category | leaves payload bytes 36 and 37 from version 19 on; the row of kind 100 names W39 from version 19 on where the next merchant has another bank | see below |

All *read*; the check of lines (`lines_check.py bounds` against `76e6a964`) lists each with its words before and after.

**`WORLD-905`, both readings.** Kind 100 (`merchant_beside_evidence`, of version 10) gives a proven request the next merchant.

- *What the text and the design say.* `WORLD-905` names the merchant and the category and nothing else. `WORLD-1598` and `world-design.md` §27.4 say that the kinds 1 to 177 make the streams of version 18 "but for the banks and the CRCs": true under either reading. The row of kind 182 names the bank where it follows ("It names that merchant and the merchant's bank"). No line says it of kind 100. Not decided.
- *Reading A, written:* the bank in the two legs stays. With `acquirers = 3`, a request at merchant 77 (bank 3) becomes one at merchant 78 (bank 1) that names bank 3: the stream breaks W39 beside W13, W23, W24, W27 and W28.
- *Reading B:* the bank follows, as for kind 182: the legs name bank 1 and W39 holds.
- *Smallest case, by hand:* the one above. Both legs are dead letters for their evidence under either reading (`WORLD-912`), so no slot and no amount differs: **0 cents**. The dead letters differ in record bytes 100 and 101 and the CRC.
- *Why A is the cheaper one:* the edit writes the bytes that it writes at version 18, the line needs no formula of the bank, and it takes one cell of the table. To reverse: one clause in `WORLD-905` and the cell.
- *Where it stands:* `WORLD-905` (the clause "and, where the base stream has rules version 19 or higher, its payload bytes 36 and 37" among what is left as it is), the row of kind 100 in `world-design.md` §18.6, and **§13, item 4, of that page, which holds both readings, the case, and the sentence that it is not decided**. B-144, open.
- No other kind of 1 to 177 edits a merchant (*by script*: the tables of kinds searched for "merchant" in their rows; 100, and 101 and 129, which change a category and a number).

## 2. Point 8: what the merge did with lines that a parent changed

`part2/lost8.py CLONE HEAD` (through `light.sh`). For each requirement line that is in the base, in both parents and in the merge (2,998 ids) it forms, by words, what each parent put in and took out against the base, and lists a line when a run that a parent put in is not in the merged line, or a run that a parent took out still is. A run that is only a list of versions or sections is passed over when the merge names every number of it.

| Class | Lines | Listed |
|---|---|---|
| both parents changed it | 163 | 46 |
| the text alone changed it | 23 | 8, of which 4 stand in the merge as on the line |
| the line alone changed it | 369 | 9 |

Two more scripts look for what that filter can hide: `names8.py` (a name in backticks, an id, a property such as W39 or a section that the text put into an old line and the merged line lacks: 7 lines) and `count19.py` (the merged line names 19 less often than the text's line: 16 of the 155 lines into which the text put a 19). Both name only lines that `lost8.py` lists. I read all 63 listed lines as the text's side and the merge have them (`lost8.py -v`), and for those that the line had ended below 19 the chain up to the line that holds at 19 (`chain.py`, and by search).

**Losses, corrected (7 listed lines, and one found through a chain).**

| Line | What was gone | Found by | Entry |
|---|---|---|---|
| `ENGINE-OPS-151`, `-153` | "9 to 18" | the reader, finding 1 | B-139 |
| `WORLD-609`, `-667` | the clause for bytes 36 and 37; the bound at 18 | the reader, finding 2 | B-140 |
| `PROOF-1454` | `--rules-version 19` | the reader, finding 4 | B-142 |
| `ENGINE-RUN-004` (`[x]`) | `Q` | the reader, finding 8 | B-145 |
| **`WORLD-109`** (`[x]`) | **"W39 where it is 19"**: the list of properties that `world::check` reports "not only the first" has W20 to W38 and W40 and not W39 | `lost8.py`, `names8.py` | B-146 |
| **`ENGINE-OPS-354`** | not a word of the text: the text bounded `ENGINE-OPS-010` at 18; on the line that one ends at 5 and its chain is `-080` (6 to 11), `-217` (12 to 16), `-354` ("17 to 19"), `-392` (19 or higher). At 19 the last two both hold, and for a leg from the wrong bank `-354` gives `op_scratch[1]` 1, 3, 4 or 6 where `-392` gives 2 | reading the chain | B-143 |

`ENGINE-OPS-354` now holds at 19 for a leg that comes from the right bank. The other reading was to end it at 18; it says the same, since `-392` gives such a leg the value of version 18. I took the clause, as the rules lines `LIMIT-028` to `-031` and `AUTH-026` have it.

**Explained: the line had ended below 19, and the line that holds at 19 has the text's clause or needs none, or the words were about lower versions (33 lines).**

| Lines | The line at 19 | Verdict |
|---|---|---|
| `ENGINE-OPS-010` | `ENGINE-OPS-392`, after the correction of `-354` | explained |
| `ENGINE-OPS-152` (9) | `ENGINE-OPS-394` | explained |
| `ENGINE-OPS-155` (9 to 13; the text: byte 2 as `acquirers-design.md` §6.3) | `ENGINE-OPS-275`: "the bytes that `card.issuer` owns of that slot as the leg left them" | explained |
| `ENGINE-TICK-091`, `-092` (9 or 10) | `ENGINE-TICK-239` (18), `-252` (19 or higher) | explained |
| `REFUND-008` (9 or 10) | `ACQUIRER-007` | explained |
| `REFUND-020` (9 or 10; the text: byte 2 the field of `ACQUIRER-021`) | `PAYOUT-024` has the clause | explained |
| `REFUND-075` (9 to 13; the text: byte 2 excepted) | `PAYOUT-080` names bit 0 of byte 0 and bytes 4 to 19 | explained |
| `REFUND-028`, `-054`, `-055`, `-065`, `-078` (9, 9 or 10, 9 to 13) | ended below 19 by earlier steps | explained; their heirs are rules lines, which `old_lines_v19.py` tries, and I did not read each |
| `WIRE-040`, `-082` (5 or lower; the text: bytes 100 and 101) | `LIFE-139`, `-143`, `-044`, `-046`, `-047`, `REFUND-015`, `ACQUIRER-009` have the exception | explained |
| `WIRE-106` (9 or lower; the text: 40 to 41 the field of `ACQUIRER-020`) | `FRONT-039` **did not have it**: the reader's finding 3, corrected (B-141) | explained after the correction |
| `PROOF-1644` (9 or 10; the text: V13 at 9 to 18) | `PROOF-2346` (19 or higher) | explained. The chain names the form of V13 anew at 14, 15, 18 and 19, each "or higher" (`PROOF-2002`, `-2066`, `-2281`, `-2346`): two forms hold at 19 by the words. That is how the line has written it at every step; not changed |
| `WORLD-629`, `-630` (7 to 16) | `WORLD-1452` (17 to 21) | explained |
| `WORLD-806`, `-815` | `WORLD-1460`, `-1470` (17 to 21) | explained |
| `WORLD-805`, `-807`, `-808`, `-835` (9 or 10) | ended by earlier steps; from 11 on the world lines say "as at rules version …" | explained; the chain of these four is not followed link by link |
| `ENGINE-RUN-301`, `-302`, `-303`, `PROOF-1604` (the text: "9 or 19") | the merged line says "9 or higher" | right |
| `ENGINE-TICK-031`, `PROOF-1196`, `-1242`, `WORLD-007` | words of the text about versions 6 and 8, which the line has in its own lines | explained |

**Right: the merged line has the text's clause in other words, or the list with 19 in it (23 lines).** `WIRE-084` (the clause, with "`R`" for "the run parameter `R`"); `LIMIT-028` to `-031` and `AUTH-026` (a clause "comes from the right bank" in the place of a bound at 18: choice 6 of step 19); `WORLD-127`, `-304`, `-632`, `-647`, `-796`, `-797`, `-800`, `-811` (lists that have 19); and the nine lines that the line alone changed: `ENGINE-RUN-274`, `-277`, `REFUND-022`, `WORLD-164`, `-202`, `-245`, `-419`, `-614`, `-778` (19 put into a list by the merge, or the clause of `ACQUIRER-020` added).

**Gaps of the join that no comparison with the parents shows** (neither parent had the words): the reader's finding 3 (`FRONT-039`, `WORLD-869`, `engine-design.md`), corrected, B-141. I searched the engine, world and proof lines and `front-of-path-specs.md` for sentences about zero payload bytes and reserved bytes (22 lines, *by script and read*): no further one that holds at 19 and wants the bank's bytes zero. And lines whose bound ends at 19 ("to 19", "19 or lower", listed by search): the engine lines among them read against version 19 (`ENGINE-OPS-013`, `-173`, `-219`, `-355`, `ENGINE-TICK-042`: no contradiction found; `ENGINE-OPS-354` is the sixth, above); of the 22 rules lines (`FRONT-040`, `-046`, `-048`, seven of `STANDIN`, eleven of `TOKEN`, `ENTRY-055`) I read two, `TOKEN-038` and `-047`, which hold through the word "routed"; `old_lines_v19.py` tries rules lines on the tables of the examples.

**The reader's finding 8.** `credit-balance-design.md` §5 names byte 2 of a REFUND slot as `wrong_bank` from 19 on; the table of `acquirers-design.md` §11 is one table; `ENGINE-RUN-004` has `Q`. It still lacks `PLACES` and `OFFERS` (versions 15 and 16), which is older than this merge; left, named in B-145.

## 3. Point 7

**B-119** names five streams: `hostile-disputes` (`PROOF-1769`, `WORLD-954`) and `hostile-credits` (`PROOF-1970`, `WORLD-1160`) beside the three. The reader's claim checked in the world design (*read*): `disputes` is `interest` with disputes (§19.1), `interest` has no late request and no advice (§16.5), `credits` is `refunds` with nothing that versions 10 to 13 add (§22.1), `refunds` has no late request and no advice (§17.5); a request for a kind without a target is refused (§8.1). Of the other sixteen fixture lines (*by script*: every line "The fixture `hostile-…` shall be the result") six are of versions 1 to 6, whose fixtures exist, and ten name their kinds one by one, leave 54 to 61 and 63 out, or say "that has a target in it". Still open, 0 cents.

**BQ9** (`versions-together-examples.md`, last example). Bought at merchant 77 (bank 3), refunded in the name of merchant 78 (bank 1) through bank 2, 30,000, taken back the next day.

- *By hand* (`part2/HAND2.md`, written before a model played it, from `ACQUIRER-028`, `-030`, `-034` to `-037`, `-040`, `-043`, `-061`, `-062`, `REFUND-016`, `PAYOUT-100` to `-104`): after the refund bank 1 stands at −30,000, bank 3 at 30,000, bank 2 at 0, the issuer at 0; after the take-back bank 1 at 0 (`day_net` 30,000, `last_net` −30,000, `last_day` 21,188), bank 3 at 30,000, the issuer at −30,000, the cardholder owes 30,000, and the mark `wrong_bank` stays 1.
- *Played:* model A and model B each 31 values, 0 differ, at the first play. No figure of the sheet was changed after it.
- *The plant* ("a take-back is booked to the bank of the purchase", `ACQUIRER-062`), the reader's P7, is the last of list `A` (plant 153) and of list `B` (plant 34) in `joined_misread.py`. On BQ9 both planted models have bank 3 at 60,000 and bank 1 at −30,000. Played against the other 114 examples of the page: none notices it, on either model. `joined_misread.py A 152 153`: noticed by the case BQ9 and by the joined stream `openings 11`; by no example of a folder's page and no folder stream.
- For a row that names another merchant the page has a new phrase, "merchant N" (`joined_rows.py`: the record names the merchant and comes through the merchant's bank unless the row names a bank). `joined_rows.py` counts 115 examples; `PROOF-2361`, `proof-design.md` and the table at the top of the page say BQ1 to BQ9.

**The form of B-117 to B-123.** `proof-design.md` §12.1 asks for a revision in *Found by* and a commit or section in *Fix*. The six corrected entries now name `495191fe` in their status. I did not put "fixed" in the place of "mitigated": §12.1 wants a guard for it that was seen to fail, and documents have none.

## 4. Choice 5 of step 19, for "For the owner"

The figure "0. Such a request can never be approved" is in `steps/19.md`, row 5 of the choices, and in no file of the repository (*by search*). That page is another agent's; I left it. In the repository the choice had no price and no alternative; `acquirers-design.md` §13 (*Decisions & Alternatives*) has a row for it now.

> **A request through the wrong bank and the points of version 20.** Taken: it uses no points, since it is not routed and only a routed request is put to the entry test (`ACQUIRER-024`, `ENTRY-013`, example BQ6). The other reading: it uses points like a request from the right bank. Smallest case (the reader's H14): `ENTRY_POINTS = 3`; a keyed request of 10,000 through bank 2, then the same request from the right bank. As taken, the second is approved, 2 points used, 10,000 held. Under the other reading the first uses 2 points and the second gets code 11: **10,000 that the cardholder cannot spend**, not 0. What the taken reading costs in turn: a stranger's requests through a wrong bank are never limited by points, and none of them can be approved.

*By hand* (keyed and unproven costs `1 + 10,000 / 10,000 = 2`; `2 + 2 > 3`, `ENTRY-009`). *Played:* the taken reading on both models (the reader's `hand19.py`, H14: 8 values, 0 differ); the other reading on a copy of model A (`part2/h14.py`): `decision_log` `0xB4`, nothing held, `entry_points` 2. Model B has no such copy.

## 5. `BREAKS.md`

Class *rules text* throughout. No entry has a seed: each was found by reading or by a script over the texts, and no program has these rules.

| Entry | What | Status |
|---|---|---|
| B-119 (rewritten) | five mutated streams whose sets lack targets | open |
| B-139 | `ENGINE-OPS-151`, `-153` asked at 19 for what 19 replaces in a refund (4,000 missed by the cardholder in a program built from `-151`) | mitigated: corrected |
| B-140 | `WORLD-609`, `-667` wanted zero in the bank's bytes | mitigated: corrected |
| B-141 | `FRONT-039`, `WORLD-869`, the engine design: bytes without the bank | mitigated: corrected |
| B-142 | `PROOF-1454` lacked 16, 18, 19 | mitigated: corrected |
| B-143 | `ENGINE-OPS-354` held at 19 beside `-392` (10,000 approved through the wrong bank in a program built from it) | mitigated: corrected |
| B-144 | `WORLD-905`: the bank of a request whose merchant an edit changes | **open** |
| B-145 | three stale sentences (free byte, table, `Q`) | mitigated: corrected |
| B-146 | `WORLD-109` lacked W39 | mitigated: corrected |

The form was checked by reading the rules of the checker (`gym/card-year/src/proof/evidence.rs`: nine fields in order, class and status beginning with an allowed word); the Rust target `proof-evidence` was not run here.

## 6. Where I had to choose

1. **`WORLD-905`:** section 1. Reading A written, B beside it; 0 cents either way.
2. **`ENGINE-OPS-354`:** a clause for the right bank, or an end at 18. The same behaviour; the clause taken.
3. **`ENGINE-RUN-004`, an `[x]` line:** add `Q` as the text had it, or leave the list as the join leaves `PLACES` and `OFFERS` out. Added: the text is final and had it under the same marker, and the join added `F`, `PAYOUT_DAYS` and `PAYOUT_CYCLES` to the same line before. A test of the build names the line (`gym/card-year/tests/run-assemble.rs`); whether it has a list of names of its own I did not read.
4. **`WORLD-109`, an `[x]` line:** W39 added with "19, 20 or 21", as W38 and W40 stand in it.
5. **The decision row about points** in `acquirers-design.md` §13: the brief asks for the figure to be corrected "where it stands", and it stands in no repository file. I wrote the alternative and its price where the design keeps rejected alternatives. To reverse: delete one row.
6. **`PROOF-1454`:** the reader names 16, 18 and 19; 13 is also absent from the line and has its own line, so it stays out.
7. **The plant is appended** to both lists, so that no plant changes its number.

## 7. Checks

Through `~/projects/light.sh`, on the clone `c` at `c96d3c0a` (`part2/checks44p2.sh`, call 43's list with the acquirers folder added; started 03:09 on 2 January), and the document checks again on `c2` at `11bcd1bf` (`part2/recheck3.sh`), which differs from `c96d3c0a` in one line of `world-specs.md` and in `BREAKS.md`. I read each list line and the output behind it, not the exit codes alone. Outputs: `~/projects/cy-scratch/part2.Mq5V/out/` and `out3/`.

**Not 0, both known, both the same before and after:**

| Check | Exit | Count at `76e6a964` (call 43) | Count now |
|---|---|---|---|
| `payments/pay_check.py misreadings` | 1 | 53 of 60 shown | 53 of 60 shown |
| `acquirers/acquirers_check.py dropped` | 1 | 2 rows of RQ37 not noticed | 358 rows left out, the same 2 rows of RQ37 not noticed |

`payments/pay_prose.py` ends 0 with 5 of 283 raised numbers not noticed, as before.

**Every other check ended 0** (77 list lines in seven groups, two of them the ones above; 14 more at the third commit, all 0):

| Check | Result |
|---|---|
| `lines_check.py bounds` against `76e6a964`, at `11bcd1bf` | **requirement lines before 6,402, now 6,402**; new 0, lost 0, duplicates none, markers changed none, network names none; 12 older lines reworded, 2 of them `[x]` (`ENGINE-RUN-004`, `WORLD-109`), each listed with its words before and after |
| `sections_check.py` | no output, exit 0 |
| `joined_check.py --landed 1..21 --read` | "errors: none"; the list of sentences that name a bound is the same at both commits |
| `joined_rows.py` | **model A and model B each 115 examples, 1,985 values, 0 differ** (114 and 1,954 before; BQ9 is the 31). Versions 18 and 19: 15 examples, 236 values each; 20 and 21: 26 examples, 459 values each; 0 differ on both models |
| `joined_rows.py raised` | 1,074 values raised by one on each model, 0 not noticed (1,049 before) |
| `joined_misread.py A 152 153` | the new plant: noticed by the case BQ9 and the stream `openings 11` |
| `joined_misread.py B` | all 34 plants of list `B` noticed, each by a case, an example or a stream; the new one by the case BQ9 and the stream `openings 11` |
| `joined_check.py` cases, beside, raised, examples, compare, later; `joined_hand.py`; `joined_kills.py lives 6`; `joined_rate.py lane`; `joined_least.py`; `joined_vectors.py check`; `joined_openings.py 200` and `below 200`; `joined_world.py`; `joined_acquirers.py below 200` and `800` | exit 0; 100 vectors, 0 wrong; versions 18 and 19: 200 runs, 0 differ |
| `acquirers_check.py` examples, compare 400, beside 300, raised, planted, clauses, vectors, misreadings; `acquirers_world.py`, `judged`, `attacks` | exit 0; 45 of 45 examples; 677 numbers raised, 0 not noticed; 54 of 54 misreadings shown; invariants violated: none |
| `credit_check.py` examples, planted, vectors, dropped, payer, compare, raised, misreadings; `credit_prose.py` | exit 0; 77 of 77 examples; 908 numbers raised, 0 not noticed; 48 of 48 misreadings shown |
| examples of `disputes/`, `payments/`, `openings/`, `second-rate/`; `disputes_refunds.py`; every `*_prose.py`; `*_docs.py lines` and `facts` of seven folders; `kinds_lines.py` | exit 0; 0 not noticed but for `pay_prose.py` above |
| `old_lines_v18.py`, `old_lines_v19.py` | faults: 0, at both commits |
| `copyscan.py` over the added lines of the diff `76e6a964..11bcd1bf` and over these pages and scripts | 17 files, 0 runs of ten words or more that stand in a rule document (run before this cell was filled in) |

**Clock** (`~/projects/clock.log`): 54 lines from 03:09 to 04:02, each "back 0 worst 0.000 s"; load 34.6 at the start, 9.5 at the end.

**The width of `BREAKS.md`:** 159 lines over 120 columns before and after; none of them mine.

## 8. Not verified

- **No Rust was run.** Neither the two document targets nor `proof-evidence`.
- **Engine, world and proof lines are read; no model plays them.** B-139, B-140, B-143 and B-146 are contradictions between lines, shown by the words.
- **Point 8 compares requirement lines.** Paragraphs, tables and example rows were compared by the reader (`prose.py`), not again by me.
- **The chains** of `REFUND-028`, `-054`, `-055`, `-065`, `-078` and of `WORLD-805`, `-807`, `-808`, `-835` were not followed link by link to 19, and of the 22 rules lines whose bound ends at 19 two were read.
- **A gap like `ENGINE-OPS-354`** (a line new on the line, written before 19 landed, that holds at 19 beside a line of 19) can stand in other chains. I read the chains of the lines that the text had bounded or given a clause, not every line that holds at 19.
- **`ENGINE-OPS-151` and `-153` at versions 14 to 18:** whether what versions 14 and later add to a refund record and slot agrees with "as `refunds-design.md` §4 and §6" I did not look at; the text had the bound at 18 and no other.
- **The other reading of choice 5** was played on a copy of model A alone.
- **BQ9** is one hand case by the author of its own hand sheet; the reader's H5 had the same figures from his own working.
