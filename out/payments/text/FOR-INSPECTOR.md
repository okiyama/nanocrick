# Payments completed: for the inspector

Rules version 15. The documents say 15 everywhere, as the plan for joining the texts asks. Sentences that list versions name 1 to 5, 7, 8 and 15, because 6 and 9 to 14 are not under this text: the merges add them. Branch `cc/pay-text`, base `cc/v8-text` at `0b46ff5a`, head `1e0409fd`, not pushed. Worktree `/home/julian/Projects/nanocrick-pay-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/payments/`. Source: the decision draft on `cc/sk-payments` at `c98822e1`, with the rulings of `out/payments/RULINGS-PAYMENTS.md`. Versions 6 and 9 to 14 are not under this text, and versions 7 and 8 were not inspected when it was written.

Read in this order: `rules/payments-design.md`; `rules/payments-examples.md` (P1, P3, P5, P8, P13, P16, P22, P31 to P33, P35, P36, P38, P46 to P49); `rules/payments-specs.md`; `decisions/payments.md`; then engine §13, world §17, proof §19; then the bounded lines at the end of this page. `NOTES.md` in this folder has the decisions on the way.

## Fix round (31 December 2026)

Head `297c294f`, two commits on `2c95f5f4`: `f558db7c` (point 1) and `297c294f` (the rest). **No rule changed, and no figure of an example.** Neither model changed (`pay_a.py`, `pay_b.py` are byte for byte those of `2c95f5f4`). What says more than before: the invariants VY7, VY8, VY9, and the report of a run, which gives the sum of the payments that came back too late. The documents in the tree are now the source: do not run `shared_edits.py` or the generators in `parts/` again.

### 1. Older lines that version 15 makes false

- **The two of the inspection are right.** `ENGINE-OPS-043` and `RULES-WIRE-017` say "lower than 15". Their form for 15: `ENGINE-OPS-098`, and new `PAY-108` and `PAY-109` (what a time stamp decides; design §5.4).
- **Three more were false, found by reading:** `ENGINE-TICK-023`, `ENGINE-TICK-027`, `ENGINE-SETTLE-083` (tests of the minimum by `cycle_payments`, which at 15 still contains what came back). Bounded; new `ENGINE-TICK-059`, `-060`, `ENGINE-SETTLE-101`.
- **Loose, now exact:** `ENGINE-TICK-001`, `-031`, `ENGINE-OPS-030`, `RULES-LIFE-020`, `RULES-LIMIT-048`, `PROOF-1399`. `INTEREST-055` and `-063` joined the list in the header of `payments-specs.md`, and `interest-specs.md` points to it.
- **Faults of the base corrected here because version 15 stands in the same sentence:** `WORLD-287`, `WORLD-304`. Version 8's fix round edits the same lines.
- **The script** `fix/old_lines_v15.py` holds older built lines against the right tables of the 62 examples and of a few made cases. It judges 205 built lines, 181 of them without a bound below 15, in 697,863 tests. No unbounded line is broken. 24 bounded lines are in it as controls: 19 are broken as they must be, and five are broken by no example (`SETTLE-026`, `-027`, `-073`, `STMT-020`, `WIRE-126`), so for those the script shows nothing. In 14 lines fewer than five tests apply; it names them.
- **By eye:** 2,016 built lines, 1,868 of them without an upper bound after the two. I read all 1,868 whole (rules 364, engine 261, proof 849, world 394), none in part, none left. The reader is the author of the text.
- Bounded older lines: 215 (were 202). The list at the end of this page is new.

### 2. The two wrong readings that nothing noticed

Both are examples, worked by hand before a model ran them, and right at the first run on both: **P56** (the added interest stands on the lowest number, 637, not on the payment credited first) and **P57** (an account opened late: 120,000, not 210,000). Five more examples: P58 (a payment that arrives days after its time stamp), P59 and P60 (a fee six and seven statements back, at a due test and at a return), P61 (`refused_sum` above 32 bits), P62 (two returns in one cycle that each add interest).

### 3. Edge audit and one behaviour for each line

- The two forks: `ENGINE-RUN-241` names `PLACES` also where the table is too large as well (the other case is `RUN-247`); `PAY-088`, `-039`, `-047`, `-091`, `-102` name version 8.
- **Split:** lines that carried two behaviours or more. With the forms of point 1 that makes 94 new lines in this round. PAY-110 to 186 (`PAY-093` and `-096` became one line for each condition), `ENGINE-OPS-103`, `-104`, `RUN-247`, `WORLD-672` to `679`, `PROOF-1480`. 344 new lines in all; every old number kept its subject.
- **Thirty more**, drawn by `random.seed(31)` from the 312 not in the inspector's draw (15 rules, 6 world, 5 proof, 4 engine): 24 gave one build. Six did not, or carried two behaviours, and are closed: `PAY-013` (whose zero bytes), `PAY-045` (unchanged by the return, not by the step), `PAY-046` (split; it could be read as forbidding the step that takes a payment back to write `interest_added`), `WORLD-664` (split), `PROOF-1455` (did not cover the interest that VY8 now recounts), `ENGINE-TICK-055` ("the day" where one TICK closes several). Drawn: PAY-007, 013, 016, 022, 037, 043, 044, 045, 046, 069, 114, 128, 134, 151, 183; WORLD-605, 615, 620, 633, 660, 664; PROOF-1439, 1442, 1453, 1455, 1457; OPS-103, 104, TICK-055, 059. Six finds in 30 is a rate, not an end: 284 new lines have had no such reading alone.
- Found beside it: `PAY-023` did not say what stays unchanged (`PAY-121`), and `PAY-100` asked for a clean barrier where `PROOF-1450` did not (it holds at any; 352 tables inside a window tried).

### 4. Open questions for the join

Rate 36.50%, 1,000 cent-days to the cent, cycle day 1, no late fees, unless said. The figures of (a) are from model A.

**(a) A corrected payment comes back.** 30,000 bought on 1 January 2028, due 24 January. A payment of 30,000 made on 20 January is entered on 5 February: 930 of interest. The correction gives 930 back, nothing is owed. On 20 February the payment comes back.
- *As if never paid:* 30,930 is owed, the 930 are charged again.
- *Interest that was given back stays given back:* 30,000 is owed, and the bad cheque has bought a month.
- *Today:* this text knows no corrected payment. Never paid, paid on 20 January and returned, or paid on 5 February and returned all end at 30,930. So the first reading is its claim carried over, but no line says it. For the late fee both texts already agree: one that has gone back does not hold again (statement text §7.3 and §13). Only the interest is open: "takes nothing back" in §7.3 there speaks of a fee, and its §13 says that a returned payment "leaves its day and gets none", which points to the first reading. The question is in design §19.

**(b) HISTORY is too short for a moved payment.** A payment that belongs to 1 February 2029 is entered on 4 February, three days late, and comes back in the step that begins with 5 April, the 60th day. To form the cycle of 1 February again, the days 2 January to 4 April are needed: 93. HISTORY has 92, and 4 April stands in the slot of 2 January. With two days it still fits.
- *More slots,* 90 plus the most days a payment can be moved.
- *Lift from the day of the credit* and take the days before it from the sums that the correction kept in its place.
- *Move `credited_day` with the payment,* here to 1 February. The 60 days then end on 2 April, the days 2 January to 1 April are 90, and 92 are enough. The price: a return on 3, 4 or 5 April is too late.
- *Today:* 92 days, proved for payments that are not moved (`PAY-074`). `PAY-043` counts the 60 days from `credited_day`; whether a correction moves that day is part of the question.

**(c) Returned payments and `DISP-145`.** That line is about money that comes *off* what a statement asked for. A return puts money back on, so it does not go through it. What meets is the judging again: after a dispute, all payments up to the next cut count for a statement (`DISP-144`). Case, late fees 3,000 and 4,100: 30,000 on a statement, minimum 2,500, and 28,000 of it disputed. The other 2,000 are paid one day after the due day. The fee is the lesser of 3,000 and the minimum: 2,500. The dispute ends for the cardholder. Without the 28,000 the statement asks for the least of 2,000 and the greater of 2,500 and 1%: 2,000. That is less than 2,500, and the 2,000 paid before the next cut meet it, so the 2,500 go back (`DISP-089`). Then the payment comes back. The smaller minimum is what decides: with 27,500 disputed, 2,500 are left, their minimum is 2,500 as before, and no fee goes back. From 27,501 on one does.
- *The fee that went back stays back:* nothing is charged.
- *The statement is judged again without the payment:* a fee falls due again, now 2,000, the lesser of 3,000 and the smaller minimum.
- *Today:* the first. The payment was not in time, so `PAY-065` charges nothing. The test made again asks for the printed `minimum_due` (`PAY-060`) and knows no smaller required amount; the join has to put that amount in its place, or a return can bring a fee for money that was never owed. No fee may go back twice. And the order can be the other way round: `DISP-144` compares with all payments credited up to the next cut, and here `STATEMENT.payments` and `cycle_payments` still contain what came back (`PAY-045`). A dispute that ends after the return would let the bounced payment earn the fee back. The join has to take returned payments out of that sum, whichever reading it chooses. Worked by hand from the lines; no model has both areas. The inspector ran the dispute without the return on both models of `cc/v11-text`: 0, 2,500 and 2,500 back for 27,500, 27,501 and 28,000.

**(d) The second rate spreads a payment.** 10,000 on the standard balance and 10,000 on the offer, minimum 2,500, which goes to the lower rate first (HR-A6). Two payments of 5,000 in one cycle: the first puts 2,500 on each balance, the second 5,000 on the standard one. The first comes back.
- *The difference between the division with it and without it:* the second alone would have put 2,500 on each. The whole 5,000 goes back on the standard balance: offer 7,500, standard 7,500.
- *Its own shares:* 2,500 back on each: offer 10,000, standard 5,000.
- *Today:* one balance, so neither. The rate text §12 asks for the first, and it fits this text's claim. HISTORY then needs day figures for each balance. Accrued interest of an offer that the payment had completed: the rate text leaves it open; design §14 here says it falls due within the same 60 days, for which `accrued_sum` has to be kept. Worked from the lines only.

**Numbers used twice** by this branch and its neighbours: INSPECT.md, section 10. The 94 new ones add to that: `ENGINE-OPS-103`, `-104`, `RUN-247`, `SETTLE-101`, `TICK-059`, `-060`, `WORLD-672` to `679`, `PROOF-1480`. The inspector's search found each of the 15 outside PAY used by at least one other branch.

**A time stamp, with the disputes text.** `DISP-148` says for 11 and higher that `WIRE-017` holds for every record but the two of a dispute; at 15 that is false for a `PAYMENT`. `PAY-108` is false for the two records of a dispute. One line has to take over the exception of the other.

### 5. Every other finding

| Finding | |
|---|---|
| 2, `INTEREST-055` | Fixed, with `-063` |
| 3, the bound holds only for a payment that comes back in time | Fixed: design §9.3, decision C5, option 7 and what is given up. The case is stated with another figure: on that day the account can spend 99,999,999; the 100,049,999 of the report is what it has bought in all, with the 50,000 from before (run on both models). The loss is the same |
| 4, the room after a return | Fixed: design §8.2, with the case; run on both models |
| 5, 6, who carries the interest; seven readings | P56 to P58. Numbers 24, 26, 27 and 29 of the report have no example of their own: vectors and invariants with the ingress find them, by the report's own table |
| 7, two cheap checks | MARK is taken in another form. As proposed, from one table, it is **refused**: when payment 5 comes back in the step of 06:00 and payment 3 in that of 12:00, 5 has the mark and both have one `returned_day`, so a right table would be named. VY8 judges it by step, with the ingress (`PAY-179`), and also `interest_added` (`PAY-178`). HELD is **refused** as an invariant: with several TICKs between two CHECKPOINTs the open holds of the crediting step stand in no table. Its three wrong programs break P1, P8, P31, P55 and others, and are named in design §13 |
| 8, contradictions between leaves | Fixed: `world-design.md` §11, `PROOF-1399` with `PAY-158`, dead letters in design §1, a second delivery of a return in §5.3. `minimums` and `interest` keep their meaning, and proof §19.1 says what each leaves out |
| 9, two sources | Fixed in design §3 |
| 10, faults of the base | `WORLD-287`, `-304` here; for version 8: `world-design.md` line 81, `proof-design.md` line 154, `WORLD-562`, and `PROOF-642`, `[x]`, false since version 3 ("only where that version is 2") |
| Part 2, no sum of late returns | Fixed: `PAY-157`, and the line `refused` |
| Part 4, "pays the minimum of his own statement never misses it" | **Not taken** as worded. In my years 10 of 2,000 end dearer in that family. I looked at the ten: each misses a minimum, and late fees make more than half of the difference. Design §17 says that |
| Part 9, 10 | §14 names what a change into 15 would lose, openings, a moved payment, and VC12 by what it says |
| Several fields in one line | Split, but **refused** for layouts (`PAY-012`, `-033` to `-036`, `RUN-244`), as in `WIRE-102` to `-106`, and for `PAY-039`, whose one behaviour is an order |
| Planted in the examples | A lost "After the TICK" line and exchanged column heads are noticed now: planted both, both named. A lost "not" is not |
| Planted in sentences, 16 not noticed | **Not closed.** Two numbers more have an equation. A sentence that states a rule is still checked by reading only |

### 6. Sections, house rules, tenets

- Design: HR-Y ids stand where the choice is stated (§3 to §9), and section numbers where a sentence states the regulation (§3, §7.1, §7.3).
- **Section 9 of `card-year-design.md`: changed.** The tables of version 15 are allocated in advance, a slot for each payment number and 24 of history for each account, about 100 more for each account of a full-size year. That strains the tenet of bounded memory in the way of the approval slots, for another reason, so it has a row of its own ("Four choices"). The row on hashing the whole table holds as it is. The long attack tier: no change, because version 15 adds nothing to `long`.

### For the coordinator

The rulings page should take two sentences from here: 639 of 6,000 years (its 10 of 5,000 counts dearer years of the draft), and that held money is *subtracted* from the room, not capped at the limit; with the cap a limit of 50,000 was bought for 3,650,000.

### Run in this round

31 December, Python with `nice -n 15`, at most two at a time. The kernel log has no suspend after 11:20.

| Command | Result |
|---|---|
| `pay_check.py examples` | 62 of 62 on each model, 1,803 values each; 4,048 states equal |
| `raised` | 1,354 numbers, 0 not noticed (before the reader compared column heads) |
| `write 80`, `vectors` | 133 vectors, 25,860 records, 0 differences |
| `planted` | 21 images, all as the table says |
| `compare 160 9000` | 240 streams, 0 differences, 0 violations; 665 returned payments |
| `misreadings 24` | 60; every one breaks an example; 51 show on the 36 streams. Twelve were named by no invariant on the streams judged (the nine that show on none, and three more). Judged on the examples that they break, nine of the twelve are named; the other three are those of design §13 |
| `pay_prose.py` | 0 wrong; 80 equations. Of 277 numbers raised in them 5 are not noticed: each is a division whose truncated result stays the same |
| `lines_check.py`, `sections_check.py` | 344 new lines, all `[ ]`, one *shall* each, all cited; none lost, no id twice, no marker changed; 311 references, 0 wrong |
| Not run again | `same`, `bound`, `pay_world.py`, `pay_years.py`: they use the models, which did not change. Of the years I played the 2,000 of the second family again: 10 dearer |

The permission system refused nothing. No Rust was written or run. The new world lines (`WORLD-672` to `679`) say in parts what one line said; `pay_world.py` was not run against them.

**For the builders, beside the list below:** `RULES_VERSIONS` becomes a list with gaps, and the tests behind `ENGINE-OPS-043` and `RULES-WIRE-017` need a version; INSPECT.md, under "Places in Rust", has files and lines.

## Leftovers (31 December 2026)

One commit on `297c294f`, `1e0409fd`, after the inspector's "Second look". No rule, figure, model, example or vector changed. Each point was checked before it was taken; none is refused.

1. **`PAY-178` was false**, as the inspector says. For P55 it asked 930 of payment 0, which came and went in one step; `PAY-152`, `-153` and `-176` ask for 0, and 0 is right. "The closed cycles" also had two readings. The line has the inspector's sentence, its end drawn into one *shall*: "…, and that of every other returned payment 0".
   Tried with a predicate in the words of the line (`fix/pay178_literal.py`), on the tables of both models, all 60 streams of the examples, P55 among them:

   | Wording | Right tables named, model A | model B |
   |---|---|---|
   | the new sentence | 0 (and 0 of 30 drawn streams) | 0 |
   | the old one, cycles closed before the step | 1, P55 | 1, P55 |
   | the old one, cycles closed at the last barrier | 22 | 22 |

   The inspector counts 24 in the last row; I did not look for the reason of the difference. The new sentence still names the wrong programs: the interest on the lowest number whenever credited (P55), on the payment credited first (P56), and not on the slot at all.
2. **`PAY-100`** says that the balance and the interest of a cut statement are those of the count and not the printed ones. In P56 the printed S2 has 259 of interest and the count 896.
3. **The questions for the join** ("Fix round", part 4): (a) the second reading is no longer put down to the statement text, and what both texts agree on for the fee is said; (b) a third way out, moving `credited_day`; (c) worked again with 28,000 disputed, and with the dispute that ends after the return.
4. **Design §13**, the phrase that a reversed hold leaves "no trace in the next image": it leaves its APPROVAL slot. What no slot has is the step in which the payment was credited.

Run again after the edit: `examples` 62 of 62 on each model, `vectors` 133 with 0 differences, `lines_check.py`, `sections_check.py` and `pay_prose.py` with nothing wrong. No suspend in between.

Open, as the inspector says: 254 new lines have had no reading alone, and the lines of the invariants (`PAY-086` to `-105`, `-158` to `-185`) should each get a predicate in its own words before the checker is built. `PAY-178` now has one.

## Where my reading differs from the rulings page or the source

1. **A return names the time stamp of its payment as well as number and amount.** The draft matched on number and amount. A payment refused under a used number can have the same amount as the good one (two minimums of 2,500); its return would then take back the good one (P36).
2. **A number beyond the last place is counted on the account, not dead-lettered.** The draft said dead letter, the rulings page says counted and summed. One slot more for each account takes every number from `PLACES` on, 65,535 included (P38).
3. **"To try", tried and not taken.** Leaving the added interest out of the minimum does not end the dearer years. Figures below.

## What was run on 30 December, at `2c95f5f4`

Python 3 in the worktree, 30 December, between 17:20 and the time of the head commit. The kernel log shows no suspend in that time. Commands in `gym/card-year/third-model/payments/`.

| Command | Result |
|---|---|
| `pay_check.py examples` | 55 of 55 examples on both models, 1,598 hand-worked values each; 3,588 states equal to those without the returned payments |
| `pay_check.py raised` | 1,214 numbers of the examples raised by one; 0 not noticed |
| `pay_check.py compare 120 5000`, `160 7000` | 420 streams on seeds 5000 on and 7000 on: 0 differences between the models, 0 violated invariants; 157,196 records, 48,943 barriers, a restart after every one of them in each model (97,886); 1153 returned payments; 4,831 refused payments; 59,156 states compared for equality |
| equality alone, on aimed streams (a scratch script round `pay_equal.compare`) | 2,280 aimed streams, 173,976 states: 0 differences |
| `pay_check.py same 60` | 120 streams of versions up to 8 unchanged in the models; 5,153 tables of version 8 and 15 compared: 0 differences. 29 streams were left at the first payment above what was owed |
| `pay_check.py bound 60` | 60 hostile streams, 0 over the bound; 100,000 after one returned payment and 150,000 after two, on a limit of 50,000 |
| `pay_check.py misreadings 24` | All 53 break an example. 50 of 53 show on the 36 streams of `misreadings 24`; the other three are rare: "the 61st day is accepted" and "capped by its own minimum alone" on 7 of 160 aimed streams each, "the added interest stands on the lowest number" on mixed stream 5114 (I looked at no larger set to the end). `misreadings 60`, on 90 streams and before the last corrections, showed 51 of the 52 that then existed. Four pass every invariant on the streams judged (design §13) |
| `pay_check.py planted` | 18 images each give exactly the invariants wanted, or none where none is expected |
| `pay_check.py write 80`, `vectors` | 128 vectors, 25,177 records, 0 differences, both models |
| `pay_years.py 3000 0`, `3000 3000` | 6,000 years, below. Run before the correction named under "What the runs found", which moves an amount from one slot to another and no balance |
| `pay_years.py ways` | the table of design §7.3 |
| `pay_world.py` | without returns the 14,886 records of version 8 but for the addresses of payments; the set `returns`: 13,795 records, 397 payments, 154 returns; W24 holds; all ten floors reached, the least by 5 (too late) and 6 (held money that goes) |
| `pay_world.py attacks` | the ten new kinds and three of the old ones, four targets each, on eight accounts: only 79, 80 and 81 dead-letter anything; every other stray return or number is counted at its place |
| `pay_prose.py` | 63 equations, 55 examples named, 107 lines cited, 4 programs of design §13, 18 images, 53 mutant rows, 11 settings, 7 bounds, the five rows of design §7.3: 0 wrong. 216 numbers raised in the equations, 0 not noticed |
| `lines_check.py`, `sections_check.py` in this folder | 250 new lines, all `[ ]`, one *shall* each, every one cited by a design document; no id twice, none lost, no marker changed; 202 old lines bounded (below); 295 references to sections exist; no card network is named in a specs file |

**How often each event occurred** in the equality run, and in how many streams:

| Event | Times | Streams |
|---|---|---|
| TICKs missing across a close between credit and return | 95 | 79 |
| a fee charged by a return | 186 | 141 |
| a minimum missed by a return | 310 | 253 |
| a return refused because it is late | 364 | 236 |
| another returned payment stood at the same time | 4,261 | 1,411 |
| held money of a returned payment | 1,399 | 908 |
| interest added | 2,736 | 1,666 |
| payments credited | 7,158 | 2,280 |
| returned | 5,320 | 2,147 |
| returned after 0 closes | 506 | 293 |
| returned after 1 closes | 655 | 361 |
| returned after 2 closes | 3,748 | 1,625 |
| returned after 3 closes | 411 | 317 |
| returned on a closing day | 1,335 | 998 |
| returned on a due day | 285 | 199 |
| returned on the 60th day | 3,822 | 1,520 |
| returned the day after a closing day | 989 | 718 |
| returned while another payment of its cycle stands | 752 | 495 |

**The comparison of years**, each side with its own late fees, 6,000 years, 29,034 returned payments. *Dearer*: the account whose payments came back owes more at the end than the same account without them.

| The good payments are | Years | Dearer, interest in the minimum (kept) | Left out | Left out with the return's fee |
|---|---|---|---|---|
| drawn amounts | 2,000 | 33 | 13 | 0 |
| the minimum the account reads itself | 2,000 | 10 | 2 | 0 |
| the minimum the account without bad payments reads | 2,000 | 596 | 165 | 0 |
| greatest difference, cents | | 40,184 | 31,701 | none |

Leaving both out is a third reading that nobody had asked for. It has no dearer year, and it opens a cheaper way to carry debt: 30,000 at 24% with a bad cheque in every second month costs 15,000 in late fees and ends at 54,959, against 22,977 and 63,771.

**What the runs found.** The first shape of the streams never showed that the fee of the month before must be capped by both minimums; a shape was written for it. **The judge found an error of the rule itself:** the added interest was written on the lowest number taken back, also when that payment had come and gone in one step and another had cost the interest (VY6 of mixed stream 5114). It now stands on the lowest number credited before the running cycle (`PAY-071`, P55); balances were never touched by it. Four misreadings broke no example until P51 to P54 were written. The generator's first set never refused a purchase that held money would have paid (W24); its limits were lowered. Two errors of mine in examples (P53, P35) were found by the models.

## Claims to check

1. **Equality** (design §8.2, `PAY-073`): after a return, balance, sum and grace equal those of the stream in which the payment was credited with 0, late fees held as charged. No tolerance.
2. **24 HISTORY slots are enough** (§8.3, `PAY-074`): 30 + 1 + 59 = 90 days of 92, and at most four statements of four. The longest case is P5, and `pay_prose.py` finds the same 90 and 4 over all cycle days and start days it tries.
3. **The bound** (§9.3, `PAY-078`): never more than `L × (1 + n)` owed for `n` returned payments. The proof goes over `B = D + W`. The reviewer's stream that took 3,650,000 on a limit of 50,000 ends at 100,000 (P32).
4. **Nothing vanishes** (§5.3, VY1): accepted payments = credited or waiting in their place + refused + exact copies, in number and amount, per account, at every barrier. Two payments with one number, one amount and one nanosecond are taken for one record delivered twice; no check can tell them apart.
5. **Versions 8 and 15 agree byte for byte** in the case of §1 (`PAY-006`): payments in order, none beyond what is owed, addresses translated.
6. **The three streams the area exists for** cost the 8,064 cents of interest that carrying 30,000 for the year costs (P46 to P49, without fees). With fees they are charged 2,708, 22,977 and 2,519 where never paying is charged 46,955.
7. **A minimum is tested again only in the cycle of the credit and the one after it.** That is my reading of comment 52(b)(2)(ii)-1.vii, and it is what makes the third stream cheap in fees.

## Changed against the source, and why

- The 60 days are a constant. The 24 slots are proved for 60. `PLACES` is a run parameter, at least `2 × C + 51`, and a line `payment_places` of the manifest.
- The whole time stamp of a payment is kept, not its second: two payments of one amount within a second would have been one.
- No marks for "after the test" and "grace lost". The day of the credit says the first by itself, also with TICKs missing.
- A step takes back, credits, and takes back again. With the credit first, a replacement cheque is held as if nothing were owed (P8).
- A replacement cheque that contains the interest the return brings is held by that part (611 cents in P47), since that interest is added after the money of the step has moved.
- V4 and V14 of the tree are bounded too. The draft did not list them.

## What reading the sources changed

Read by me as text in the issue of 2026-12-22: 1026.5, .10, .11, .52, .54 with their comments in Supplement I, 12 CFR 229.31 and 1005.6.

- **Comment 14(c)-5.ii.B** names a cheque returned unpaid as a case in which a finance charge of an earlier cycle is shown as an adjustment. The draft did not have it. The added interest has a line of its own on the statement (design §10).
- **1026.5(b)(2)(ii)(B)(1)(ii)** has no exception for returned payments, and 1026.54(b)(2) lifts only 1026.54. In the strictest reading even the bad cheque kept its own statement free. The design says so (§8.4).
- **Comment 52(b)(2)(i)-2** dates the cap of a returned payment by the day of the *return*. The rule takes the lesser of that and the minimum that was missed.
- **1005.6(b)(3)** counts 60 days from the bank's statement, not from the transfer. The 60 days are a house rule and graded so.
- The transaction rules of the card network say nothing on a cardholder who pays the card bill. Searched, 6.1 and 6.11.7 read.

## Forks taken, for Julian

All 26 questions of the draft are taken as it recommends, except as said at the top. For a specialist, with cases in cents:

1. **A statement paid in time still bears interest when the payment for the one before it comes back.** 30,000 on the January statement paid on 20 January by a cheque that bounces on 3 February; 50,000 on the February statement paid in full and in time. By the rule the next cycle costs 1,189, exactly as for a cardholder who never paid January. The kinder reading spares the 50,000: 598. This is version 8's own fork and not a second one: if that is turned, this turns with it and no line here changes. *Recommended:* leave both or turn both. *Rests on* 1026.54(b)(2) against 1026.5(b)(2)(ii)(B). *Cost to reverse:* one mark, in version 8.
2. **The interest and the fee that a return adds are in the next minimum.** A cardholder who goes on paying the old minimum can miss the new one, and is charged a late fee more (up to 40,184 over a year in the drawn cases). *Recommended:* keep. *Cost to reverse:* one term of a formula, and `returned_interest` has the amount already.
3. **Late fees are held as charged, and there is no returned-payment fee.** Who owes 30,000 and sends a bad cheque for all of it each month pays 2,708 in fees in a year; who sends nothing pays 46,955. *Recommended:* keep for this version; the regulation allows a returned-payment fee in place of the late fee, and it would take most of the gap back. *Cost to reverse:* a parameter and a few lines.
4. **60 days from the credit.** No source gives a number. *Cost to reverse:* a smaller number is one constant; a larger one needs more HISTORY slots.
5. **Money beyond what was owed waits 60 days**, also for honest cardholders who pay ahead: with a limit of 50,000 and nothing owed, a payment of 20,000 leaves 50,000 to spend, not 70,000. It departs from 1026.11(a)(2). *Recommended:* keep; it is what bounds the loss. *Cost to reverse:* one term of the room.
6. **A second payment under a used number is not credited.** It departs from 1026.10. *Recommended:* keep; no generated stream has one, and the count shows it. *Cost to reverse:* a rule for giving it a number of its own.

## Numbers taken

Record kind 20; slot kinds PAYMENT and HISTORY; LEDGER `32..40`; VY1 to VY10; HR-Y1 to HR-Y10; facet `PAY`, 001 to 186; engine lines OPS-097 on, TICK-053 on, SETTLE-098 on, RUN-240 on; WORLD-604 to 679; PROOF-1427 to 1480; property W24; draw concern 19; mutation kinds 73 to 82; engine §13, world §17, proof §19. **The line numbers, W24, the mutation kinds and the section numbers collide with `cc/rate-text`**, which stands on the same base. The later merge renumbers, in the documents themselves.

## Shared-file changes to revisit

They were written by `shared_edits.py` and since edited by hand. After a merge, the lists of versions are what conflicts.

- `rules/rules-design.md`: header, §1, §2.1, §2.4, §3.2, §3.4, §4.1, §4.4, §5.6, §6.1, §6.3, §6.5, §6.6, §7, §9, §10, §11, §14, §17. `rules/rules-specs.md`: 44 lines. `rules/approval-parts-specs.md`: 1 line.
- `card-year-design.md`: 4 lines in §4, §5 and §6.
- `engine/engine-design.md`: §13 is new, older lines in §3.2, §4.3, §5.1, §5.4, §7 and §12.5. `engine/engine-specs.md`: 27 lines.
- `world/world-design.md`: §17 is new, 29 older lines in §1, §2, §4.6, §5, §6.1, §7.1, §8.1, §9, §11, §15.3 and §16.7. `world/world-specs.md`: 106 lines, nearly all lists of versions.
- `proof/proof-design.md`: §19 is new, two lines of §2. `proof/proof-specs.md`: 24 lines.
- "lower than 15" and "up to version 14" bound the window of payment numbers and the due test. They cover versions 9 to 14 as they land.
- Lists such as "5, 7, 8 or 15" need 6 and 9 to 14 at the merge, and "Eight rules versions" in the world leaf its count.
- Six needs on version 8 are appended to `out/v8/FOR-FIX-ROUND.md`.
- When refunds, disputes, a payout, an offer or a changed limit land: design §14 says what each has to take up.

## For the builders

Rust tests that read a file changed here, found by a search; I ran none:

- `tests/proof-core/versions.rs:606` reads `world/world-specs.md` and asks that every line with "scale `release`" has an ignored test. No new line has these words.
- `tests/proof-errors.rs:164` reads the table after "The suite must be able to fail." in `proof/proof-design.md`. That passage was not touched.

What will need work: `RULES_VERSIONS` and every list of known versions; the record kinds (20 is unknown today); `slot_count` in the wire module, the manifest writer and `check`; the operator that writes a PAYMENT slot; a table that is larger by `PLACES + 25` slots for each account. `vectors.json` has streams for the oracle.

## Not verified

- No Rust was written or run. The models were not compared with the Rust oracle.
- Models, judge and examples come from one author. They are written two ways, and the judge recounts from the records alone, but a misreading that I share with myself is in all of them.
- The rules of the US clearing house for bank debits were not opened. No value rests on them.
- 1026.7(b), .12 and .13 were not read closely. Disputes are a need here, no rule.
- The commands, the manifest reader and `set_rules_version` have no model. Run times and the size of a full-size table on disk were not measured.
- The largest amounts were tried on few streams; the 128-bit product in the interest of a closed cycle is argued, not forced.
- Refunds, payouts, offers, disputes and changing accounts are in no stream.
- `WORLD-304` and `WORLD-562` disagree about version 8 on the base. Left as they are.

## The bounded lines, before and after

- ENGINE-OPS-049 [x]: "2 or higher, if" -> "2 or higher and lower than 15, if"
- ENGINE-OPS-046 [x]: "2 or higher, if" -> "2 or higher and lower than 15, if"
- ENGINE-OPS-039 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- ENGINE-OPS-041 [x]: "2 or higher, the" -> "2 or higher and lower than 15, the"
- ENGINE-OPS-045 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- ENGINE-OPS-047 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- ENGINE-OPS-051 [x]: "3 or higher, the" -> "3 or higher and lower than 15, the"
- ENGINE-OPS-052 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- ENGINE-OPS-053 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- ENGINE-OPS-054 [x]: "3 or higher, the" -> "3 or higher and lower than 15, the"
- ENGINE-OPS-043 [x]: "at every `R`." -> "at every `R` lower than 15."
- ENGINE-OPS-030 [x]: "or higher (`NC-GYM-CARD-ENGINE-OPS-053`)," -> "or higher and lower than 15 (`NC-GYM-CARD-ENGINE-OPS-053`),"
- ENGINE-OPS-048 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- ENGINE-TICK-001 [x]: "When the" -> "Where `R` is lower than 15, when the"
- ENGINE-TICK-020 [x]: "2 or higher, at" -> "2 or higher and lower than 15, at"
- ENGINE-TICK-021 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- ENGINE-TICK-023 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- ENGINE-TICK-026 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- ENGINE-TICK-027 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- ENGINE-TICK-029 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- ENGINE-TICK-030 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- ENGINE-TICK-031 [x]: "4 or higher, when" -> "4 or higher and lower than 15, when"
- ENGINE-SETTLE-083 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- ENGINE-RUN-144 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, `Options::apply_version`" -> "8 or 15, `Options::apply_version`"
- ENGINE-RUN-145 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 15, then"
- ENGINE-RUN-146 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 15, then"
- ENGINE-RUN-148 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 15, then"
- ENGINE-RUN-036 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 15, then"
- ENGINE-RUN-228 [ ]: "with `R` 7 or" -> "with `R` 7, 8 or"; "7 or 8 and" -> "8 or 15 and"
- ENGINE-RUN-229 [ ]: "with `R` 7 or" -> "with `R` 7, 8 or"; "7 or 8 and" -> "8 or 15 and"
- ENGINE-RUN-234 [ ]: "rules versions 7 and" -> "rules versions 7, 8 and"; "7 and 8 and" -> "8 and 15 and"
- ENGINE-OPS-091 [ ]: "8 or higher, the" -> "8 or higher and lower than 15, the"
- ENGINE-TICK-044 [ ]: "8 or higher, when" -> "8 or higher and lower than 15, when"
- ENGINE-TICK-045 [ ]: "8 or higher, `Settlement`" -> "8 or higher and lower than 15, `Settlement`"
- PROOF-575 [ ]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8." -> "8 or 15."
- PROOF-577 [ ]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 15, then"
- PROOF-646 [ ]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 and" -> "8 or 15 and"
- PROOF-666 [ ]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, also" -> "8 and 15, also"
- PROOF-583 [ ]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- PROOF-175 [x]: "invariants V14, V15" -> "invariants V14, where the rules version of the manifest is lower than 15, V15"
- PROOF-586 [ ]: "invariants V19 and V20" -> "invariants V19 and, where that version is lower than 15, V20"
- PROOF-587 [ ]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- PROOF-588 [ ]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- PROOF-589 [ ]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- PROOF-591 [ ]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- PROOF-176 [x]: "report V14, V15" -> "report V14, where the rules version of the manifest is lower than 15, V15"
- PROOF-182 [x]: "report V14, V15," -> "report V14, where the rules version of the manifest is lower than 15, V15,"
- PROOF-597 [ ]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 15, then"
- PROOF-1056 [ ]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- PROOF-1171 [ ]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- PROOF-1174 [ ]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- PROOF-1177 [ ]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- PROOF-1319 [ ]: "version than 7 and" -> "version than 7, 8 and"; "7 and 8, whatever" -> "8 and 15, whatever"
- PROOF-1375 [ ]: "version than 8, whatever" -> "version than 8 and 15, whatever"
- PROOF-1377 [ ]: "`proof-design.md` §18.1, with" -> "`proof-design.md` §18.1, at version 15 with the additions of §19.1 there, with"
- PROOF-1395 [ ]: "shall evaluate VI1, VI2," -> "shall evaluate VI1 and VI2,"; "VI1, VI2, VI3" -> "and VI2, where that version is lower than 15, VI3"
- PROOF-1396 [ ]: "8 or higher, when" -> "8 or higher and lower than 15, when"
- PROOF-1398 [ ]: "8 or higher, the" -> "8 or higher and lower than 15, the"
- PROOF-1399 [ ]: "skipped, and VI5 where" -> "skipped, and where that"; "and VI5 where it" -> "and where that version is lower than 15 and it"; "has no ingress." -> "has no ingress, VI5 as well."
- RULES-LIFE-020 [x]: "8) that `SETTLE-050` sets" -> "8) that `SETTLE-050`, at version 15 `PAY-077`, sets"
- RULES-LIFE-048 [ ]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)" -> "..= A × (2"; "slot_count − 1`) or" -> "A × (2 + C + N)`) or"
- RULES-LIMIT-048 [ ]: "forms that `LIFE-113` and, in" -> "forms that `LIFE-113`, in"; "version 8 or" -> "version 8 to 14 `INTEREST-077` and in version 15 or"; "8 or higher, `INTEREST-077`" -> "15 or higher `PAY-102`"; "or higher, `INTEREST-077` give" -> "or higher `PAY-102` give"
- RULES-WIRE-124 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 15, then"
- RULES-WIRE-013 [ ]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8), in" -> "8 or 15), in"
- RULES-WIRE-017 [x]: "When two" -> "Where the run parameter `R` is lower than 15, when two"
- RULES-WIRE-126 [x]: "2 or higher, the" -> "2 or higher and lower than 15, the"
- RULES-WIRE-030 [x]: "The card" -> "Where the run parameter `R` is lower than 15, the card"
- RULES-WIRE-127 [x]: "2 or higher, the" -> "2 or higher and lower than 15, the"
- RULES-WIRE-072 [x]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)," -> "..= A × (2"; "slot_count − 1`), then" -> "A × (2 + C + N)`), then"
- RULES-WIRE-078 [x]: "C ..= slot_count −" -> "C ..= A ×"; "..= slot_count − 1`)," -> "..= A × (2"; "slot_count − 1`), then" -> "A × (2 + C + N)`), then"
- RULES-WIRE-130 [x]: "2 or higher, if" -> "2 or higher and lower than 15, if"
- RULES-WIRE-131 [x]: "2 or higher, if" -> "2 or higher and lower than 15, if"
- RULES-WIRE-132 [x]: "2 or higher, if" -> "2 or higher and lower than 15, if"
- RULES-WIRE-134 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-WIRE-148 [x]: "3 or higher, the" -> "3 or higher and lower than 15, the"
- RULES-WIRE-149 [x]: "3 or higher, the" -> "3 or higher and lower than 15, the"
- RULES-AUTH-049 [x]: "`R` >= 2, every" -> "`R` >= 2 and < 15, every"
- RULES-AUTH-050 [x]: "`R` >= 2, every" -> "`R` >= 2 and < 15, every"
- RULES-AUTH-053 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-AUTH-055 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-AUTH-056 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-AUTH-057 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-AUTH-073 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-AUTH-074 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-SETTLE-060 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-SETTLE-061 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-SETTLE-062 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-SETTLE-063 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-SETTLE-064 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-SETTLE-092 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-SETTLE-093 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-SETTLE-069 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-SETTLE-070 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-SETTLE-071 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-SETTLE-072 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-SETTLE-073 [x]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-SETTLE-050 [x]: "When an" -> "Where the run parameter `R` is lower than 15, when an"
- RULES-SETTLE-066 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-STMT-045 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-STMT-046 [x]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-INV-004 [ ]: "When a" -> "Where the run parameter `R` is lower than 15, when a"
- RULES-INV-014 [x]: "When a" -> "Where the run parameter `R` is lower than 15, when a"
- RULES-INV-032 [ ]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-INV-033 [ ]: "2 or higher, when" -> "2 or higher and lower than 15, when"
- RULES-INV-036 [ ]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-INV-037 [ ]: "3 or higher, when" -> "3 or higher and lower than 15, when"
- RULES-INV-021 [ ]: "3 or higher, V24" -> "3 or higher and lower than 15, V24"; "`INV-037`); V22 (`INV-033`) needs" -> "`INV-037`); V22 (`INV-033`), which is not evaluated where `R` is 15 or higher, needs"
- WORLD-005 [x]: "§2.6, §2.7, §15.1 or" -> "§2.6, §2.7, §15.1, §16.1 or"; "§15.1 or §16.1 the" -> "§16.1 or §17.1 the"
- WORLD-007 [x]: "If the" -> "Where the rules version is lower than 15, if the"
- WORLD-243 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 15, then"
- WORLD-244 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, an" -> "8 and 15, an"
- WORLD-303 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, and" -> "8 or 15, and"; "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, and" -> "8 or 15, and"; "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, and" -> "8 or 15, and"
- WORLD-304 [x]: "above 7 an" -> "above 7 other than 8 and 15 an"
- WORLD-305 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, then" -> "8 and 15, then"
- WORLD-344 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, an" -> "8 and 15, an"
- WORLD-345 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 parameters" -> "8 or 15 parameters"
- WORLD-346 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 parameters" -> "8 or 15 parameters"
- WORLD-374 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, an" -> "8 and 15, an"
- WORLD-375 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 parameters" -> "8 or 15 parameters"
- WORLD-376 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 parameters" -> "8 or 15 parameters"
- WORLD-377 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 parameters" -> "8 or 15 parameters"
- WORLD-409 [ ]: "than 5, 7 and" -> "than 5, 7, 8 and"; "7 and 8, an" -> "8 and 15, an"
- WORLD-410 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8 have" -> "8 or 15 have"
- WORLD-411 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8 have" -> "8 or 15 have"
- WORLD-412 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8 whose" -> "8 or 15 whose"
- WORLD-270 [x]: "`domain_id = ledger(a)`, `account_slot" -> "`domain_id = ledger(a)` where the rules version is lower than 15, `account_slot"
- WORLD-085 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8), or" -> "8 or 15), or"
- WORLD-088 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, and" -> "8 or 15, and"
- WORLD-091 [x]: "to 5, 7 and" -> "to 5, 7, 8 and"; "7 and 8 with" -> "8 and 15 with"
- WORLD-100 [x]: "The card" -> "Where the rules version is lower than 15, the card"
- WORLD-216 [x]: "§2.6, §2.7, §15.1 or" -> "§2.6, §2.7, §15.1, §16.1 or"; "§15.1 or §16.1, or" -> "§16.1 or §17.1, or"
- WORLD-273 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 15, the"
- WORLD-276 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 15, the"
- WORLD-278 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8 has" -> "8 and 15 has"
- WORLD-279 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 lacks" -> "8 or 15 lacks"
- WORLD-358 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 15, the"
- WORLD-359 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8 has" -> "8 and 15 has"
- WORLD-360 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 lacks" -> "8 or 15 lacks"
- WORLD-361 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 manifest" -> "8 or 15 manifest"
- WORLD-381 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 15, the"
- WORLD-382 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 15, the"
- WORLD-383 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8 has" -> "8 and 15 has"
- WORLD-384 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 lacks" -> "8 or 15 lacks"
- WORLD-385 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 manifest" -> "8 or 15 manifest"
- WORLD-423 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, the" -> "8 or 15, the"
- WORLD-424 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, the" -> "8 or 15, the"
- WORLD-425 [ ]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8 has" -> "8 and 15 has"
- WORLD-426 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8 lacks" -> "8 or 15 lacks"
- WORLD-427 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8 has" -> "8 or 15 has"
- WORLD-429 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, and" -> "8 or 15, and"
- WORLD-280 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8 and" -> "8 and 15 and"
- WORLD-313 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8." -> "8 and 15."
- WORLD-325 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, then" -> "8 or 15, then"
- WORLD-109 [x]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, and," -> "8 or 15, and,"; "it is 7 or" -> "it is 7, 8 or"; "7 or 8, and W23" -> "8 or 15, W23"; "it is 8, that" -> "it is 8 or 15, and W24 where it is 15, that"
- WORLD-113 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, if" -> "8 and 15, if"
- WORLD-121 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, if" -> "8 and 15, if"
- WORLD-127 [x]: "version is neither 7" -> "version is none of"; "is neither 7 nor" -> "is none of 7,"; "neither 7 nor 8," -> "none of 7, 8"; "7 nor 8, if" -> "of 7, 8 and 15, if"
- WORLD-128 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, if," -> "8 and 15, if,"
- WORLD-223 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, `world::check`" -> "8 and 15, `world::check`"
- WORLD-225 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, when" -> "8 and 15, when"
- WORLD-282 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 15, the"
- WORLD-283 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, the" -> "8 or 15, the"
- WORLD-284 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, a" -> "8 or 15, a"
- WORLD-285 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, a" -> "8 or 15, a"
- WORLD-286 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, `world::check`" -> "8 and 15, `world::check`"
- WORLD-388 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, a" -> "8 or 15, a"
- WORLD-389 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, where" -> "8 and 15, where"
- WORLD-437 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, if" -> "8 or 15, if"
- WORLD-438 [ ]: "is 5, 7 or" -> "is 5, 7, 8 or"; "7 or 8, if" -> "8 or 15, if"
- WORLD-439 [ ]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8, `world::check`" -> "8 and 15, `world::check`"
- WORLD-312 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, `world::check`" -> "8 and 15, `world::check`"
- WORLD-132 [x]: "4, 5, 7 and" -> "4, 5, 7, 8 and"; "7 and 8, or" -> "8 and 15, or"
- WORLD-150 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, `payments`" -> "8 or 15, `payments`"
- WORLD-287 [x]: "but 5, in" -> "but 5, 7, 8 and 15, in"
- WORLD-289 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, `world::mutate`" -> "8 or 15, `world::mutate`"
- WORLD-445 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8, `world::mutate`" -> "8 or 15, `world::mutate`"
- WORLD-364 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 base" -> "8 or 15 base"
- WORLD-394 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8 base" -> "8 or 15 base"
- WORLD-447 [ ]: "version 5, 7 or" -> "version 5, 7, 8 or"; "7 or 8 base" -> "8 or 15 base"
- WORLD-165 [x]: "for a `PAYMENT`) and" -> "for a `PAYMENT` of a rules version below 15) and"
- WORLD-295 [x]: "`domain_id` to `ledger(b)`, with" -> "`domain_id` to `ledger(b)` where the rules version is lower than 15, with"
- WORLD-301 [x]: "ascending order, and" -> "ascending order, at rules version 15 in `domain_id`, and"
- WORLD-191 [x]: "of 5, 7 and" -> "of 5, 7, 8 and"; "7 and 8 and" -> "8 and 15 and"
- WORLD-194 [x]: "4, 5, 7 or" -> "4, 5, 7, 8 or"; "7 or 8, `payments`" -> "8 or 15, `payments`"
- WORLD-469 [ ]: "version than 7 and" -> "version than 7, 8 and"; "7 and 8, an" -> "8 and 15, an"
- WORLD-470 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8 have" -> "8 or 15 have"
- WORLD-471 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8 have" -> "8 or 15 have"
- WORLD-472 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8 whose" -> "8 or 15 whose"
- WORLD-503 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, the" -> "8 or 15, the"
- WORLD-504 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, the" -> "8 or 15, the"
- WORLD-506 [ ]: "`rules_version` is neither 7" -> "`rules_version` is none of"; "is neither 7 nor" -> "is none of 7,"; "neither 7 nor 8" -> "none of 7, 8"; "nor 8 has" -> "7, 8 and 15 has"
- WORLD-507 [ ]: "`rules_version` is 7 or" -> "`rules_version` is 7, 8 or"; "7 or 8 lacks" -> "8 or 15 lacks"
- WORLD-508 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8 has" -> "8 or 15 has"
- WORLD-510 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, and" -> "8 or 15, and"
- WORLD-516 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, `world::check`" -> "8 or 15, `world::check`"
- WORLD-517 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, `world::check`" -> "8 or 15, `world::check`"
- WORLD-518 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, `world::check`" -> "8 or 15, `world::check`"
- WORLD-519 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, if" -> "8 or 15, if"
- WORLD-520 [ ]: "version is 7 or" -> "version is 7, 8 or"; "7 or 8, if" -> "8 or 15, if"
- WORLD-521 [ ]: "version is neither 7" -> "version is none of"; "is neither 7 nor" -> "is none of 7,"; "neither 7 nor 8," -> "none of 7, 8"; "7 nor 8, `world::check`" -> "of 7, 8 and 15, `world::check`"
- WORLD-524 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8, `world::mutate`" -> "8 or 15, `world::mutate`"
- WORLD-526 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8 base" -> "8 or 15 base"
- WORLD-527 [ ]: "rules version 7 or" -> "rules version 7, 8 or"; "7 or 8, `world::mutate`" -> "8 or 15, `world::mutate`"
- WORLD-558 [ ]: "version than 8, an" -> "version than 8 and 15, an"
- WORLD-559 [ ]: "version 8 have" -> "version 8 or 15 have"
- WORLD-560 [ ]: "version 8 have" -> "version 8 or 15 have"
- WORLD-561 [ ]: "version 8 with" -> "version 8 or 15 with"
- WORLD-584 [ ]: "version is 8, the" -> "version is 8 or 15, the"
- WORLD-585 [ ]: "`rules_version` is not 8" -> "`rules_version` is neither 8"; "not 8 has" -> "neither 8 nor 15 has"
- WORLD-586 [ ]: "is 8 lacks" -> "is 8 or 15 lacks"
- WORLD-587 [ ]: "version 8 has" -> "version 8 or 15 has"
- WORLD-589 [ ]: "version is 8, and" -> "version is 8 or 15, and"
- WORLD-591 [ ]: "version is 8, if" -> "version is 8 or 15, if"
- WORLD-592 [ ]: "version is not 8," -> "version is neither 8"; "is not 8, `world::check`" -> "is neither 8 nor 15, `world::check`"
- WORLD-596 [ ]: "version 8 base" -> "version 8 or 15 base"
