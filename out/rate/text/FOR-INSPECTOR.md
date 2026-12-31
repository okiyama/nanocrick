# A second rate with payment allocation: for the inspector

Rules version 16. Branch `cc/rate-text`, base `cc/v8-text` at `0b46ff5a`, head `8a5eca49`, not pushed. The second look read `5b8305a6`; after it one commit gives fork 9 its amount and corrects world §16.1, §16.3 and the note on `WORLD-663`. The first inspection read `57f830b2`; the section "Fix round" says what changed since. The other sections describe the text as it now is, except "What was run", whose table is of `57f830b2`. Worktree `/home/julian/Projects/nanocrick-rate-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/second-rate/`. Source: `cc/sk-second-rate` at `11405646`, with the rulings of `out/rate/RULINGS-RATE.md`. Versions 6 and 9 to 15 are not under this text, and version 8 was not inspected when it was written.

Read in this order: `rules/second-rate-design.md`, `rules/second-rate-examples.md` (T1, T3, T5, T8, T9, T15, T17, T20, T21, T23, T25, T30, T35 to T38), `rules/second-rate-specs.md`, `decisions/second-rate.md`; then engine §13, world §17, proof §19; then the shared text (below). `NOTES.md` in this folder has the hand work.

## Fix round

Answer to `out/rate/text-inspect/INSPECT.md`. Every finding was checked here first; none is refused. New lines: `OFFER-121`, `ENGINE-TICK-060`, `-061`, `WORLD-663`, `PROOF-1478` to `-1480`. New examples: T35 to T38. Nothing was renumbered.

### The three blocking findings

**1. The marks of grace beside the table.** Confirmed with model B: over T17 no single stop, no stop at every barrier and not `T17-aimed` (epochs 51, 100, 214) shows the loss. T8 shows it when stopped at any of the epochs 56 to 93, T27 and T2 at 56 to 62. The lost accrued sum shows over T17 at 11 to 214, over T28 at 11 to 33 and in `T17-aimed`. I took the further stop: `PROOF-1478` runs an example whose line "Run" names the ends of the process in these lives (T27, T28), the mutant's row names it, and `PROOF-1479` has T27 without a stop pass. `PROOF-1475` now speaks of the accrued sum alone.

**2. `PROOF-1477` selected nothing.** Design §10 has the three rows with T33 as finder, and two more for the two text errors planted in this round.

**3. Old lines against `IN_OFFER`.** The five lines leave bit 4 aside where `OFFERS` is 1. I then read every line of versions 1 to 8 that gives a whole value of `APPROVAL.flags`, says "unchanged" or "no other byte", or speaks of the one posted balance, its sum, its grace test or its minimum. **More of the same kind, now corrected:**

| Line | What was untrue with an offer | Counterpart |
|---|---|---|
| `PROOF-186` `[x]` | a set flag is a violation in a well-formed stream; an offer purchase has bit 4 | the line itself, bit 4 aside; the row "no approval flag" of the proof design as well |
| `PROOF-1194` | `AFTER_END` is the last entry of the line `flags` | `PROOF-1480` |
| `ENGINE-TICK-047` | the amount left out of the day's addition belongs to one of two sums | `TICK-060` |
| `ENGINE-TICK-048` | a value reached by one sum and one division | bounded to an account without a running offer |
| `ENGINE-TICK-050` | one full-balance test before the close | `TICK-061` |

**Read and right as they are:** `LIFE` 003, 008, 015, 023, 024, 027, 030, 031, 037, 080 to 082, 091, 093, 099, 101, 103, 105, 106, 109, 110, 112; `SETTLE` 031, 040, 046, 050, 053 to 090 (examples), 066, 073 to 076, 091; `STMT` 011, 017, 033 to 056, 065 to 103; `INV` 004, 010, 011, 014, 024, 029, 033 to 037; `WIRE` 111; `INTEREST` 023, 024, 037, 040, 044, 045, 047, 054, 056, 057, 063 (its counterpart is `OFFER-121`), 064, 068, 074, 079, 080, 082; `WORLD` 404, 494, 546; `PROOF` 558, 1219, 1220; `ENGINE-OPS` 008, 012, 014, 026, 028, 036, 040, 043, 047, 062 to 068, 073, 089, 093, 096; `ENGINE-TICK` 001, 003, 010, 018, 024, 030, 031, 036, 038, 040, 041, 043 to 046, 049, 051.

### Finding 4: a credit between new debits of both balances

Worked by hand and right. **T36** is the inspector's account at 36.50%: the offer ends with nothing left and 1,320,000 cent-days that are not charged. With the standard debit first 1,415 are charged. **T35** is the mirror in an ordinary cycle: the standard debit first, 9,000 of 10,000 left on the offer. Both wrong orders are planted; one breaks T35 alone and the other T36 alone, no table alone shows either, and VA5 shows both with the ingress.

- **Streams.** A new family `credit` makes the case on purpose, half of it in the last two cycles. Counted while model A plays: **84 streams of the comparison have it**, 43 in an ordinary cycle and 41 in the last two, no difference and no violation (60 of the family by itself, 24 among the 156 of the two mixed runs).
- **World.** The set `offers` did not have the case. It has a new way of paying, `over` (the statement and 30,000 more), weight 6, more bursts (60 per 1,000) and the least amount 4,000 beside 1. `WORLD-663` is the floor. The set has 22,744 records instead of 14,122, 24 offers, sha256 `1066cc1c…9c330`. The new floor rests on **one** case; the two that rested on one have 2 and 3 now.

### The others

| Finding | Answer |
|---|---|
| 5, two kinds of error no table shows | Taken. Design §10 has both, and the page of the decision is qualified. The cent that is wrong only inside a step is planted: it changes 25 of the 33 examples, no table alone shows it in any, the ingress in all 25 |
| 6, `WORLD-304` | Taken, for 16: "for 0, 6, every number from 9 to 15 and any number above 16". **To merge by reading:** the fix round of version 8 writes "0, 6 and any number above 8", refunds correct the same line for 9. Right at every step is: every number that no landed version has |
| 7, `PROOF-1447` | Taken. One cent of `offer_balance`, `posted_balance` as it was; said once more in proof §19.2 |
| 7, `ENGINE-TICK-047` | Taken, above |
| 7, form of the shown amounts | Taken, `OFFER-121` |
| 7, head of `engine-specs.md` | Taken: code 8 with `R` 7, 8 or 16 |
| 7, two sentences on commands | Taken, for version 8 and higher and for 16 |
| 7, comment 7(b)-1.ii | Taken. Design §8 says that this figure is not shown |
| Sources, comment 53-1 | Taken. Design §3 and the decision have "consistent with applicable law and regulatory guidance" |

**Two gaps that I found beside the report.** T38: a declined purchase that is cleared is judged by its clearing, and nothing tested it. T37: the year of an interest total is the year of the closing day, not of the cut.

### What `rate_prose.py` had passed over

- Both rows "beside the table": it accepted any row that names `T17-aimed` without a run. It now plays the three stops, plays T27 with its own, and plays the "expected to pass" half without one.
- Every example after the first in a row that names several. All of them hold.
- The rows with T31, T32 or T34 as finder whose error was not planted: byte 73, the OFFER slot of another account, a window of 13 cycles. All three are planted and are found by T32.
- Numbers of three digits in the sentences of an example, and every number that the design or the decision quotes from an example. One was wrong: design §3 quoted 20,000 and 50,000 for T3, which has 9,000 and 60,000. Corrected.

All 66 mutant rows are now played, and a row without a planted error is a fault.

### Runs of this round

| Command | Result |
|---|---|
| `examples` | 38 of 38 on both models, 2,744 values each; 33 are streams |
| `raised` | 2,707 raised or taken out, 0 not noticed |
| `compare 45 300`, `compare 45 345` | 156 streams, 87,876 records, 34,506 barriers, 1,216 single restarts, 66,512 in a row: 0 differences, 0 violations |
| the family `credit` alone, seeds 700 to 759 | 60 streams, 37,882 records, 0 differences, 0 violations; accrued interest charged in 16 and deciding a minimum in 6, which was thin before |
| the family `late` alone, seeds 300 to 359 | 60 streams, 0 differences, 0 violations; a quarter now has an offer for a second account at the slot of the first |
| `misreadings 40` | 66 of 66 show on a stream and break an example; 7 pass every invariant, two beside the table and five in a text. Run in two halves: the first 54 before the family `late` got its second account, the last 12 after, because one of them (the slot of another account) showed on no stream until then. Two needed more than the 66 streams: 1 of 161 (what the step of the end posted costs from its first day), 1 of 129 (the year by the day of the cut) |
| `split` | 5,910, as before |
| `planted` | 22 of 22 |
| `write 66`, `vectors` | 66 vectors, 25,036 records, 0 differences; six are of the new family |
| `rate_world.py`, `w24`, `attacks` | 15 floors hold; W24 for the 24 offers; the kinds 73 to 77 as before |
| `rate_prose.py` | 141 equations, 66 mutant rows, 68 settings, 22 images, 7 wrong programs: 0 wrong. 514 raised, 0 not noticed |
| `interest_prose.py` | 55 mutant rows, 48 settings, 6 bounds, 0 wrong; 427 raised, 0 not noticed |
| `lines_check.py` | 2,970 lines before, 3,230 now, 260 new, all `[ ]`; 179 reworded, 72 of them `[x]`; no marker changed |

No Rust was written or run. The two passages that Rust tests read (the lines with "scale `release`" in `world-specs.md`; the table after "The suite must be able to fail." in `proof-design.md`) are as they were.

### The forks, both views

| Fork | Mine | The inspector's |
|---|---|---|
| Accrued interest in the next minimum in full | Keep: one formula. No source settles it | Would keep it, and puts it first on the specialist's list: a customer who never missed a payment becomes late by the formula. He may want the interest of the month alone in the minimum |
| The minimum to the lower rate first | Keep (HR-A6). The interest-free amount on the statement protects the cardholder | Lawful, but it surprises: 6,544 against 4,255 of interest in his account. The evidence is agreements of 2016 to 2019; ask for a present one |
| A credit in the last two cycles | The offer first | Agrees; kinder, 0 against 1,415 |
| Settings of the generator | Invented and marked so | Agrees; asked for more cases behind two floors, which they have |
| Grace by balance; what is left takes the standard grace; a refused offer; no offer at rate 0; returned goods | As in "Forks taken" | Agrees |

**For the specialist, with more weight than before:** an offer purchase that posts in the last two cycles is on no statement, and a payment reaches it only as surplus. The inspector's case: 60,000 deferred, 15,000 more posting on 14 July, 50,000 paid on 20 July. By the last statement 6,266 of accrued interest are charged, by the balances of the day of crediting 0. Comment 53-2 allows both, and **no missing TICK is needed**.

### For the join, and for the builders

- "Version 8" in this text is the version directly below on this base. Where the sentence compares streams or tables ("Beside version 8", `OFFER-003`, `-004`, `ENGINE-TICK-055`, `WORLD-613`), read it again when 9 to 15 stand between.
- Lists of versions end in "8 and 16"; the versions between go in by reading.
- More places in Rust than the list below had: `src/wire/consts.rs:6`, `src/wire/plan.rs:245`, `src/run/inputs.rs:49-72`, `src/world/params.rs:302`, `src/proof/check.rs:40-47` (`approval_flags`), `src/proof/probe/toy.rs:77,128`, `oracle/src/settle/tests.rs:1705`; tests that take a number as unknown: `tests/world-params/pay.rs:167-177`, `src/world/mutate/tests/payments.rs:201`, `tests/world-check.rs:216,575,1075,1114`, `tests/wire.rs:1786`.

## Where the division leaves the regulation, and against whom

In a well-formed stream I found no departure from the words of 1026.53, over 22 accounts worked by hand (`NOTES.md` §1). In four cases the cardholder is worse off than under another reading. The first two are departures, and they need a missing TICK.

1. **A payment on the first day of the last two cycles, with no TICK between the cut and the payment.** 20,000 standard and 50,000 deferred on the statement, 22,500 paid. The step credits before it closes the older cycle, so 20,000 go to the standard part. 1026.53(b)(1)(i) wants all of it on the offer. Design §14.1.
2. **A statement cut so late that it is due after the offer ends.** Comment 53(b)-2 does not count its cycle, so the turn should have begun a cycle earlier. Nobody can know that when the turn begins.
3. **A purchase of the offer that posts in the last two cycles** is on no statement, and a payment covers the standard part of the statement before it (T23: 10,000 to the standard part while 8,000 of the offer are left). Read by the balances of the day of crediting, the offer would get it all. Comment 53-2 allows the statement's balances. It can cost the whole accrued interest, and it happens in ordinary streams.
4. **The minimum goes to the lower rate first.** Outside the section (comment 53-1), and the least favourable order by rate that it allows. T3: who pays exactly the standard part of 9,000 has 2,500 of it left and loses its grace.

Beside the division: a purchase requested on the evening before the window whose amount arrives in it gets no offer (comment 55(b)-4 would date it by the amount); and a step that closes `end_day` late counts what the offer posted since as left on it (T26), which can only happen with a missing TICK.

## Changed against the source, and why

- **The days of an offer are epoch days**, not days of the run: they are compared with `closing_day`.
- **OFFER_STATEMENT has `status` and `flags` in bytes 40 and 41**, after five sums of eight bytes. The source gave no offsets.
- **The first OFFER_STATEMENT belongs to the closing day before the window.** A step after midnight can post a purchase of the first day before it cuts the statement of the day before. The balance is then on that statement, and without the slot nothing says which part of it is the offer's.
- **A credit goes to the offer's debits first in the last two cycles.** The source sent it to the dearer debit always. It is money that was not used, and 1026.53(b) wants such money on the deferred balance there.
- **What one balance has below 0 on a day that a late step closes counts against the other** (T25). With a floor for each, an account would bear interest on days on which it owes nothing.
- **VA4 is one statement about one amount**, not a line for each mark: a table that says the minimum was missed and the whole statement was covered is wrong, and three single lines accept it.
- **VI2 and VI3 of version 8 are taken up in VA4**, VI5 in VA5, as the source foresaw.
- The decision has no open questions and no draft marks. Refunds, disputes and returned payments stand in the design as needs (§12).

## What reading the sources changed

Read by me as text, issue 2026-12-22, the hashes of `card-year-design.md` §8.2: 1026.7, .9, .12, .13, .14, .16, .52, .53, .54, .55 with their comments in Supplement I, and beside them the bulletin of 2014 and the passages of the report of 2017 on grace and deferred interest. **I did not open the five cardholder agreements**; the design says so and quotes the decision for them.

- Comment 53(b)-2 is where case 2 above comes from. The source did not have it.
- 1026.52(b)(2)(i)(A) caps the fee at the minimum that was missed. With accrued interest in the minimum the cap is higher, and nothing forbids it (design §6.9).
- Comments 7(b)-1.ii and -1.iii want a deferred balance and its accrued interest under names of their own. The text of a statement follows them (design §8).
- 1026.55(b)(3)(iii) carries the plain sentence that no run shows protected balances (design §3; `OFFER-007`).

## What was run

Python 3 in the worktree, 30 December, nothing locked. Commands in `gym/card-year/third-model/second-rate/`.

| Command | Result |
|---|---|
| `rate_check.py examples` | 34 of 34 examples on both models, 2,416 hand-worked values each; 29 of them are streams |
| `rate_check.py raised` | 2377 numbers raised by one and rows taken out; 0 not noticed |
| `rate_check.py compare 45 300`, `compare 45 345` | 134 streams, 0 differences, 0 violations; 74,246 records, 27,864 barriers, 1,040 single restarts, 53,228 in a row. 125 streams with offers, 5 at this version without, 4 at versions 3, 7 and 8. 901 statements with an offer. **Thin:** accrued interest was charged in 4 and decided a minimum in 3 |
| the late family alone, seeds 300 to 359 | 60 streams, 0 differences, 0 violations. Run by a scratch script, since that family got offers just out of range after the two runs above |
| `rate_check.py split` | 5,910 divisions agree cent by cent, in both models and by the conditions of VA1; one cent moved is always seen |
| `rate_check.py misreadings 40` | 56 of 56 planted misreadings show on a stream and break an example. 5 pass every invariant: two keep state beside the table and show only after a restart, three are wrong in a text only |
| `rate_check.py planted` | 22 images each give only the invariant wanted, or none where none is expected |
| `rate_check.py vectors` | 60 vectors, 22,506 records, 0 differences, both models |
| `rate_world.py` | `interest` at this version without offers has the records of version 8, 14,886. The set `offers`: 14,122 records, 24 offers, 12 of each kind; the 14 floors hold |
| `rate_world.py w24`, `attacks` | W24 holds for the 24 offers. Kinds 73, 74 and 77 dead-letter the offer at each of 8 accounts, 75 changes no table, 76 gives state 4. W24 breaks for 73, 75 and 76, W11 for 77 |
| `rate_prose.py` | 115 equations, the examples named, the wrong programs of design §10, 22 planted images, 59 mutant rows, 68 settings, 6 bounds, 95 bytes named in lines: 0 wrong. numbers raised in the equations: 419 not noticed 0 |
| `../interest/interest_prose.py` | still 0 wrong after my edits to the text of version 8 |

**What the runs found.** The first `compare 90 300` (112 streams, no difference between the models) gave one violation, and the text was wrong, not the models. `OFFER-103` asked every approval with a confirmed approval for a request in the window. A purchase that cleared first keeps what its clearing decided, whatever request comes later. The line now asks it only where `NO_APPROVAL` is clear; T15 has the case as approval 10. The two runs in the table are after the correction and include the stream that failed.

Three things about `misreadings`. It ran in two halves over 46 streams, before the late family existed and with the judge as it was before that correction. Two misreadings then showed on none of 406 streams ("each balance has its own floor", "five further cycles are accepted"). The late family was written for them, and they now show on 4 and 2 of 56. Four more are rare: 1 of 220 twice, 1 of 141, 1 of 46. The 56 were judged again on examples with the corrected judge, up to four each.

Scripts beside this page: `lines_check.py` (3,223 lines, 253 new; ids unique, every cited id exists, every new id cited by a design document, one "shall" each, all `[ ]`; no marker of an old line changed; no network named in a specs file) and `sections_check.py` (it reports one of 313 references, "§14.1 there" in proof §19.5; it means the design of the second rate, and is right).

**Rust: not run.** The two tests that read a file changed here are named under "For the builders"; the inspector runs them.

## Claims to check

1. **VA1 leaves one division** while payments do not exceed the statement (design §9.1 has the argument; `rate_check.py split` asks 5,910 cases and moves one cent each way).
2. **VA1 does not decide where a surplus went.** VA5 does, with the ingress (T9; two rows of proof §19.4).
3. **`OFFERS = 0` is version 8 byte for byte for every stream**, and `OFFERS = 1` for every stream without an offer and without a record addressed behind version 8's table (`OFFER-003`, `OFFER-004`, T29).
4. **The order in a step**: debits, credit, payments, taking in (design §6.1). An offer never sees a purchase of its window before it is taken in.
5. **The turn is asked for at the start of the step** (design §6.3).
6. **Nothing but the OFFER slot brings a restart back** (design §9.3, T27, T28, `T17-aimed` in proof §19.6).
7. **Bounds** (design §5): `accrued_sum` below 9.9 × 10^15.
8. **The refusal**: `OFFER-005` and `ENGINE-RUN-245`, `-246` refuse every change of version from or to 16, beside `SWITCH-037` of the base.
9. **No Rust line of the engine is asked for.** Two of settlement's fields lie in zones of operators that write no OFFER slot (engine §13.1). LEDGER has had the same since version 8.

## Numbers taken

`RULES-OFFER` 001 to 121; `ENGINE-OPS` 097 to 102; `ENGINE-TICK` 053 to 061; `ENGINE-SETTLE` 098 to 100; `ENGINE-RUN` 240 to 246; `WORLD` 604 to 663; `PROOF` 1427 to 1480. World property W24, draw concerns 19 and 20, mutation kinds 73 to 77. House rules HR-A1 to HR-A14, invariants VA1 to VA7. Record kind 16, bit 4 of `APPROVAL.flags`, the two slot kinds. Response codes, reason codes and bytes of existing slots: none beyond the allotment.

All but the `RULES-OFFER` numbers are the next free ones **on my base**. Every version that lands under this one takes from the same rows, so expect to renumber them at the merge; the parts of each leaf stand in one section at its end, which makes that a search and replace.

**The number of the version** is 16 in every document. `rate_a.py` has it as `RV`, and the other models take it from there. `rate_prose.py` fails when a document has the letters.

## Forks taken, for Julian

The twenty questions of the draft are taken as it recommends. For each of these I took the reading that is cheaper to reverse, and it is my recommendation. The first four decide money or a mark.

1. **Accrued interest enters the next minimum in full.** T20: 30,000 bought, 2,500 paid each month, 15,000 left on the last day, 4,817 accrued. The next minimum is 5,015; the 2,500 that were enough before are short, and a late fee of 3,000 follows. Left out, the minimum is 2,500 and the payment is in time. No source settles it. Reversing: one term of a formula and one sentence on the statement.
2. **Grace for each balance by itself.** An account that carries an offer of 100,000 and pays its other purchases of 20,000 with the minimum on top pays no interest on them. By the practice of the 2014 bulletin it would pay from the day of each purchase. Reversing: two lines, no byte, and the result of most accounts with an offer.
3. **A credit used in the last two cycles goes to the offer first** (above). It decides whether accrued interest is charged when an account in credit buys in the last weeks. Reversing: one line.
4. **What is left at the end takes the grace of the standard balance.** The kinder reading. Reversing: one mark.
5. **A refused offer is refused for good, and no later one counts** (T31). Otherwise whether a second offer counts would depend on when the first was judged. Reversing: one state.
6. **An account at a rate of 0 has no offer**, deferred interest included, since no rate is lower. Reversing: one comparison.
7. **The settings of the generator are invented** (world §17.1).
8. **Interest accrued on goods that are returned** is not decided here, because no refund exists. Design §12 names the fork: with an example of the decision draft, 60,000 for 151 days, 5,957. The reading that gives it back is recommended there.

9. **The balances of the last statement, for an offer purchase that posts in the last two cycles.** With a TICK at every midnight it can cost the accrued interest. At 24.00%, 35,000 of the offer and 20,000 beside it stand on the statement of 1 July, 15,000 of the offer post on 14 July, 50,000 are paid on 20 July: 6,266 are charged, against 0 by the balances of the day of crediting. **The question for the specialist:** does comment 53-2 reach an offer purchase that posts in the last two cycles? I keep the last statement, because the comment permits it and asks for one method from cycle to cycle. The inspector finds the method permitted too, and no comment on this case. Reversing costs more than the others: no slot keeps whether a purchase posted before or after a payment. Design §14.1 and §17, decision element 4.

## What no check sees

Design §10 has the list. The ones a specialist should know: where a surplus went cannot be told from a table; whether the turn should have begun a cycle earlier cannot be known; and the texts of a statement are in no slot, so a wrong interest-free amount shows only in the text itself.

## Shared-file changes to revisit

`shared_edits.py` with `parts/` in this folder made them for `57f830b2`; the fix round edited the files themselves, so the script now refuses to run. After a merge the lists of versions are the places that conflict.

- `rules/rules-design.md`: header, §1, §2.1, §2.3, §3.2, §3.4, §4 (id kinds, APPROVAL `flags`), §6, §7, §10, §11, §12, §14, §16, §17. `rules/rules-specs.md` (note at the head and 8 lines), `rules/interest-design.md` (§3 and §11, one sentence each), `rules/interest-specs.md` (31 lines), `rules/approval-parts-specs.md` (5), `rules/approval-life-specs.md` (1).
- `card-year-design.md`: list of versions, path table, landing order, open question 2.
- `engine/engine-design.md`: §13 is new; lists of versions, `RULES_VERSIONS`, the order of refusals. `engine/engine-specs.md`: 15 lines.
- `world/world-design.md`: §17 is new; "Eight rules versions", the list of sets, §5.2, §6.1, §7.1, §9. `world/world-specs.md`: 105 lines, nearly all lists of versions.
- `proof/proof-design.md`: §19 is new; one row of §18.5 (1026.53 is not exercised *without offers*). `proof/proof-specs.md`: 14 lines.
- "`OFFERS` is not 1" bounds the lines of version 8 and below that the offer changes, and "bit 4 aside" those on the flags of an approval. It stays right whatever number the version gets.
- **When merchant refunds and disputes land:** `S`, `O` and VA1 are read less their amounts, for each balance.

## For the builders

Rust tests that read a file changed here, found by a search; I ran none:

- `tests/proof-core/versions.rs:606` reads `world/world-specs.md` and asks that every line with "scale `release`" has an ignored test. No line with these words was added.
- `tests/proof-errors.rs:164` reads the table after "The suite must be able to fail." in `proof/proof-design.md`. That passage was not touched.
- No other file under `tests/`, `src/` or `oracle/` opens a document of `docs/intent/gym/card-year/`.

Places that will need work when the version is built: `RULES_VERSIONS` and every list of known versions; the reader of the record kinds (16 is unknown today and stands in tests of unknown kinds, if they go that high); `slot_count` in the wire module, the manifest writer and `check`; the reserved bits of `APPROVAL.flags`; the last lines of `card-year run`.

## Not verified

- No Rust was written or run. The models were not compared with the Rust oracle.
- Both models, the judge and the examples come from one author. They are written two ways (one keeps balances and works out the division, the other keeps a list of debits and places cents), but a misreading that I share with myself is in both.
- `set_rules_version`, the manifest reader and the commands have no model. The digest of `offers` comes from the Python generator alone. The floor of `hostile-offers`, the floor of the kills and all run times were not computed.
- `T17-aimed` (proof §19.6): the sums at the survivors were read off model A at those barriers. No kill was made.
- The floors of the set `offers` hold, one of them by one case (`WORLD-663`, a credit too small for debits of both balances). One cent left on the last day has 2, accrued interest that decides a minimum 3. A change of the generator can empty them.
- Whether each mutant can be made in one place in Rust is for the lane that builds it.
- `WORLD-304` is corrected here for 16, see "Fix round", point 6.


## The changed lines, before and after

No marker changed and no line was lost. A word of context stands on each side; `;` separates the places of one line.

### Rules

| Line | Mark | Before -> after |
|---|---|---|
| RULES-WIRE-124 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, then the" -> "7, 8 and 16, then the" |
| RULES-WIRE-013 |   | "3, 4, 5, 7 or 8)," -> "3, 4, 5, 7, 8 or 16),"; "5, 7 or 8), in a" -> "7, 8 or 16), in a" |
| RULES-WIRE-030 | x | "The card year's" -> "Where the run parameter `OFFERS` is not 1, the card year's" |
| RULES-WIRE-072 | x | "× C ..= slot_count − 1`), then the" -> "× C ..= A × (2 + C + N)`), then the" |
| RULES-WIRE-078 | x | "× C ..= slot_count − 1`), then the" -> "× C ..= A × (2 + C + N)`), then the" |
| RULES-INTEREST-012 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-019 |   | "is 8 or higher, when an" -> "is 8 or higher and `OFFERS` is not 1, when an" |
| RULES-INTEREST-020 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-021 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-028 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-029 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-030 |   | "is 8 or higher, when an" -> "is 8 or higher and `OFFERS` is not 1, when an" |
| RULES-INTEREST-031 |   | "is 8 or higher, the card" -> "is 8 or higher and `OFFERS` is not 1, the card" |
| RULES-INTEREST-032 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-033 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-034 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-035 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-039 |   | "is 8 or higher, when an" -> "is 8 or higher and `OFFERS` is not 1, when an" |
| RULES-INTEREST-041 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-042 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-043 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-052 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-058 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-059 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-060 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-061 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-062 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-065 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-066 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-067 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-069 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-072 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-073 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-075 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-077 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-INTEREST-078 |   | "is 8 or higher, when a" -> "is 8 or higher and `OFFERS` is not 1, when a" |
| RULES-LIFE-048 |   | "× C ..= slot_count − 1`) or differs" -> "× C ..= A × (2 + C + N)`) or differs" |
| RULES-LIFE-099 |   | "is 7 or higher, when a" -> "is 7 or higher and `OFFERS` is not 1, when a" |
| RULES-LIFE-105 |   | "is 7 or higher, when a" -> "is 7 or higher and `OFFERS` is not 1, when a" |
| RULES-LIFE-112 |   | "is 7 or higher, for an" -> "is 7 or higher and `OFFERS` is not 1, for an" |
| RULES-LIFE-008 | x | "is 4 or higher, the card" -> "is 4 or higher and `OFFERS` is not 1, the card" |

### Engine

| Line | Mark | Before -> after |
|---|---|---|
| ENGINE-RUN-144 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, `Options::apply_version` is" -> "7, 8 or 16, `Options::apply_version` is" |
| ENGINE-RUN-145 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, then it" -> "7, 8 and 16, then it" |
| ENGINE-RUN-146 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, then it" -> "7, 8 and 16, then it" |
| ENGINE-RUN-148 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, then it" -> "7, 8 and 16, then it" |
| ENGINE-RUN-036 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, then `start`" -> "7, 8 and 16, then `start`" |
| ENGINE-RUN-228 |   | "parameters with `R` 7 or 8" -> "parameters with `R` 7, 8 or 16"; "`R` 7 or 8 and an" -> "7, 8 or 16 and an" |
| ENGINE-RUN-229 |   | "parameters with `R` 7 or 8" -> "parameters with `R` 7, 8 or 16"; "`R` 7 or 8 and `N`" -> "7, 8 or 16 and `N`" |
| ENGINE-RUN-234 |   | "at rules versions 7 and 8" -> "at rules versions 7, 8 and 16"; "versions 7 and 8 and `None`" -> "7, 8 and 16 and `None`" |
| ENGINE-OPS-091 |   | "is 8 or higher, the operators" -> "is 8 or higher and `OFFERS` is not 1, the operators" |
| ENGINE-TICK-044 |   | "is 8 or higher, when the" -> "is 8 or higher and `OFFERS` is not 1, when the" |
| ENGINE-TICK-045 |   | "is 8 or higher, `Settlement` shall" -> "is 8 or higher and `OFFERS` is not 1, `Settlement` shall" |

### World

| Line | Mark | Before -> after |
|---|---|---|
| WORLD-005 | x | "§2.5, §2.6, §2.7, §15.1 or §16.1" -> "§2.5, §2.6, §2.7, §15.1, §16.1 or §17.1"; "§2.7, §15.1 or §16.1 the broken" -> "§15.1, §16.1 or §17.1 the broken" |
| WORLD-007 | x | "If the parameters" -> "Where `offers_per_account` is not 1, if the parameters" |
| WORLD-243 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, then it" -> "7, 8 and 16, then it" |
| WORLD-244 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, an unknown" -> "7, 8 and 16, an unknown" |
| WORLD-303 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, and none" -> "7, 8 or 16, and none"; "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, and neither" -> "7, 8 or 16, and neither"; "is 4, 5, 7 or 8," -> "is 4, 5, 7, 8 or 16,"; "5, 7 or 8, and none" -> "7, 8 or 16, and none" |
| WORLD-305 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, then `world::generate`" -> "7, 8 and 16, then `world::generate`" |
| WORLD-344 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, an unknown" -> "7, 8 and 16, an unknown" |
| WORLD-345 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 16"; "5, 7 or 8 parameters lies" -> "7, 8 or 16 parameters lies" |
| WORLD-346 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 16"; "5, 7 or 8 parameters whose" -> "7, 8 or 16 parameters whose" |
| WORLD-374 | x | "than 4, 5, 7 and 8," -> "than 4, 5, 7, 8 and 16,"; "5, 7 and 8, an unknown" -> "7, 8 and 16, an unknown" |
| WORLD-375 | x | "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or 16"; "5, 7 or 8 parameters lies" -> "7, 8 or 16 parameters lies" |
| WORLD-376 | x | "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or 16"; "5, 7 or 8 parameters is" -> "7, 8 or 16 parameters is" |
| WORLD-377 | x | "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or 16"; "5, 7 or 8 parameters whose" -> "7, 8 or 16 parameters whose" |
| WORLD-409 |   | "version than 5, 7 and 8," -> "version than 5, 7, 8 and 16,"; "5, 7 and 8, an unknown" -> "7, 8 and 16, an unknown" |
| WORLD-410 |   | "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or 16"; "5, 7 or 8 have a" -> "7, 8 or 16 have a" |
| WORLD-411 |   | "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or 16"; "5, 7 or 8 have a" -> "7, 8 or 16 have a" |
| WORLD-412 |   | "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or 16"; "5, 7 or 8 whose `request_limit_permille`" -> "7, 8 or 16 whose `request_limit_permille`" |
| WORLD-085 | x | "3, 4, 5, 7 or 8)," -> "3, 4, 5, 7, 8 or 16),"; "5, 7 or 8), or another" -> "7, 8 or 16), or another" |
| WORLD-088 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, and the" -> "7, 8 or 16, and the" |
| WORLD-091 | x | "2 to 5, 7 and 8" -> "2 to 5, 7, 8 and 16"; "5, 7 and 8 with the" -> "7, 8 and 16 with the" |
| WORLD-100 | x | "The card year's" -> "Where `offers_per_account` is not 1, the card year's" |
| WORLD-216 | x | "§2.5, §2.6, §2.7, §15.1 or §16.1," -> "§2.5, §2.6, §2.7, §15.1, §16.1 or §17.1,"; "§2.7, §15.1 or §16.1, or parameters" -> "§15.1, §16.1 or §17.1, or parameters" |
| WORLD-273 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, the card" -> "7, 8 or 16, the card" |
| WORLD-276 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, the card" -> "7, 8 or 16, the card" |
| WORLD-278 | x | "3, 4, 5, 7 and 8" -> "3, 4, 5, 7, 8 and 16"; "5, 7 and 8 has a" -> "7, 8 and 16 has a" |
| WORLD-279 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 16"; "5, 7 or 8 lacks a" -> "7, 8 or 16 lacks a" |
| WORLD-358 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, the card" -> "7, 8 or 16, the card" |
| WORLD-359 | x | "3, 4, 5, 7 and 8" -> "3, 4, 5, 7, 8 and 16"; "5, 7 and 8 has a" -> "7, 8 and 16 has a" |
| WORLD-360 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 16"; "5, 7 or 8 lacks the" -> "7, 8 or 16 lacks the" |
| WORLD-361 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 16"; "5, 7 or 8 manifest has" -> "7, 8 or 16 manifest has" |
| WORLD-381 | x | "is 4, 5, 7 or 8," -> "is 4, 5, 7, 8 or 16,"; "5, 7 or 8, the card" -> "7, 8 or 16, the card" |
| WORLD-382 | x | "is 4, 5, 7 or 8," -> "is 4, 5, 7, 8 or 16,"; "5, 7 or 8, the card" -> "7, 8 or 16, the card" |
| WORLD-383 | x | "of 4, 5, 7 and 8" -> "of 4, 5, 7, 8 and 16"; "5, 7 and 8 has one" -> "7, 8 and 16 has one" |
| WORLD-384 | x | "is 4, 5, 7 or 8" -> "is 4, 5, 7, 8 or 16"; "5, 7 or 8 lacks one" -> "7, 8 or 16 lacks one" |
| WORLD-385 | x | "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or 16"; "5, 7 or 8 manifest has" -> "7, 8 or 16 manifest has" |
| WORLD-423 |   | "version is 5, 7 or 8," -> "version is 5, 7, 8 or 16,"; "5, 7 or 8, the card" -> "7, 8 or 16, the card" |
| WORLD-424 |   | "version is 5, 7 or 8," -> "version is 5, 7, 8 or 16,"; "5, 7 or 8, the card" -> "7, 8 or 16, the card" |
| WORLD-425 |   | "none of 5, 7 and 8" -> "none of 5, 7, 8 and 16"; "5, 7 and 8 has a" -> "7, 8 and 16 has a" |
| WORLD-426 |   | "`rules_version` is 5, 7 or 8" -> "`rules_version` is 5, 7, 8 or 16"; "5, 7 or 8 lacks a" -> "7, 8 or 16 lacks a" |
| WORLD-427 |   | "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or 16"; "5, 7 or 8 has a" -> "7, 8 or 16 has a" |
| WORLD-429 |   | "version is 5, 7 or 8," -> "version is 5, 7, 8 or 16,"; "5, 7 or 8, and none" -> "7, 8 or 16, and none" |
| WORLD-280 | x | "3, 4, 5, 7 and 8" -> "3, 4, 5, 7, 8 and 16"; "5, 7 and 8 and nothing" -> "7, 8 and 16 and nothing" |
| WORLD-313 | x | "3, 4, 5, 7 and 8." -> "3, 4, 5, 7, 8 and 16."; "5, 7 and 8." -> "7, 8 and 16." |
| WORLD-325 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, then the" -> "7, 8 or 16, then the" |
| WORLD-109 | x | "version is 5, 7 or 8," -> "version is 5, 7, 8 or 16,"; "5, 7 or 8, and, in" -> "7, 8 or 16, and, in"; "where it is 7 or 8," -> "where it is 7, 8 or 16,"; "is 7 or 8, and W23 where" -> "7, 8 or 16, W23 where"; "where it is 8, that the" -> "where it is 8 or 16, and W24 where it is 16, that the" |
| WORLD-113 | x | "none of 5, 7 and 8," -> "none of 5, 7, 8 and 16,"; "5, 7 and 8, if a" -> "7, 8 and 16, if a" |
| WORLD-121 | x | "none of 5, 7 and 8," -> "none of 5, 7, 8 and 16,"; "5, 7 and 8, if a" -> "7, 8 and 16, if a" |
| WORLD-127 | x | "rules version is neither 7 nor 8, if the" -> "rules version is none of 7, 8 and 16, if the" |
| WORLD-128 | x | "none of 5, 7 and 8," -> "none of 5, 7, 8 and 16,"; "5, 7 and 8, if, in" -> "7, 8 and 16, if, in" |
| WORLD-223 | x | "none of 5, 7 and 8," -> "none of 5, 7, 8 and 16,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and 16, `world::check` shall" |
| WORLD-225 | x | "none of 5, 7 and 8," -> "none of 5, 7, 8 and 16,"; "5, 7 and 8, when the" -> "7, 8 and 16, when the" |
| WORLD-281 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 16"; "5, 7 or 8 is not" -> "7, 8 or 16 is not" |
| WORLD-282 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, the manifest's" -> "7, 8 or 16, the manifest's" |
| WORLD-283 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, the `PAYMENT`" -> "7, 8 or 16, the `PAYMENT`" |
| WORLD-284 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, a `PAYMENT`" -> "7, 8 or 16, a `PAYMENT`" |
| WORLD-285 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, a `PAYMENT`" -> "7, 8 or 16, a `PAYMENT`" |
| WORLD-286 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and 16, `world::check` shall" |
| WORLD-388 | x | "version 4, 5, 7 or 8," -> "version 4, 5, 7, 8 or 16,"; "5, 7 or 8, a `CLEARING`" -> "7, 8 or 16, a `CLEARING`" |
| WORLD-389 | x | "of 4, 5, 7 and 8," -> "of 4, 5, 7, 8 and 16,"; "5, 7 and 8, where a" -> "7, 8 and 16, where a" |
| WORLD-437 |   | "version is 5, 7 or 8," -> "version is 5, 7, 8 or 16,"; "5, 7 or 8, if the" -> "7, 8 or 16, if the" |
| WORLD-438 |   | "version is 5, 7 or 8," -> "version is 5, 7, 8 or 16,"; "5, 7 or 8, if a" -> "7, 8 or 16, if a" |
| WORLD-439 |   | "none of 5, 7 and 8," -> "none of 5, 7, 8 and 16,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and 16, `world::check` shall" |
| WORLD-312 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, `world::check` shall" -> "7, 8 and 16, `world::check` shall" |
| WORLD-132 | x | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, or the" -> "7, 8 and 16, or the" |
| WORLD-150 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, `payments` and" -> "7, 8 or 16, `payments` and" |
| WORLD-289 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, `world::mutate` shall" -> "7, 8 or 16, `world::mutate` shall" |
| WORLD-445 |   | "rules version 5, 7 or 8," -> "rules version 5, 7, 8 or 16,"; "5, 7 or 8, `world::mutate` shall" -> "7, 8 or 16, `world::mutate` shall" |
| WORLD-364 | x | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 16"; "5, 7 or 8 base unchanged" -> "7, 8 or 16 base unchanged" |
| WORLD-394 | x | "version 4, 5, 7 or 8" -> "version 4, 5, 7, 8 or 16"; "5, 7 or 8 base unchanged" -> "7, 8 or 16 base unchanged" |
| WORLD-447 |   | "rules version 5, 7 or 8" -> "rules version 5, 7, 8 or 16"; "5, 7 or 8 base unchanged" -> "7, 8 or 16 base unchanged" |
| WORLD-191 | x | "none of 5, 7 and 8" -> "none of 5, 7, 8 and 16"; "5, 7 and 8 and the" -> "7, 8 and 16 and the" |
| WORLD-194 | x | "3, 4, 5, 7 or 8," -> "3, 4, 5, 7, 8 or 16,"; "5, 7 or 8, `payments` and" -> "7, 8 or 16, `payments` and" |
| WORLD-469 |   | "rules version than 7 and 8," -> "rules version than 7, 8 and 16,"; "than 7 and 8, an unknown" -> "7, 8 and 16, an unknown" |
| WORLD-470 |   | "of rules version 7 or 8" -> "of rules version 7, 8 or 16"; "version 7 or 8 have a" -> "7, 8 or 16 have a" |
| WORLD-471 |   | "of rules version 7 or 8" -> "of rules version 7, 8 or 16"; "version 7 or 8 have an" -> "7, 8 or 16 have an" |
| WORLD-472 |   | "of rules version 7 or 8" -> "of rules version 7, 8 or 16"; "version 7 or 8 whose `split_permille`," -> "7, 8 or 16 whose `split_permille`," |
| WORLD-503 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or 16,"; "is 7 or 8, the card" -> "7, 8 or 16, the card" |
| WORLD-504 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or 16,"; "is 7 or 8, the card" -> "7, 8 or 16, the card" |
| WORLD-506 |   | "whose `rules_version` is neither 7 nor 8 has" -> "whose `rules_version` is none of 7, 8 and"; "7 nor 8 has a" -> "of 7, 8 and 16 has a" |
| WORLD-507 |   | "whose `rules_version` is 7 or 8" -> "whose `rules_version` is 7, 8 or 16"; "is 7 or 8 lacks a" -> "7, 8 or 16 lacks a" |
| WORLD-508 |   | "of rules version 7 or 8" -> "of rules version 7, 8 or 16"; "version 7 or 8 has a" -> "7, 8 or 16 has a" |
| WORLD-510 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or 16,"; "is 7 or 8, and none" -> "7, 8 or 16, and none" |
| WORLD-516 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or 16,"; "is 7 or 8, `world::check` shall" -> "7, 8 or 16, `world::check` shall" |
| WORLD-517 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or 16,"; "is 7 or 8, `world::check` shall" -> "7, 8 or 16, `world::check` shall" |
| WORLD-518 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or 16,"; "is 7 or 8, `world::check` shall" -> "7, 8 or 16, `world::check` shall" |
| WORLD-519 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or 16,"; "is 7 or 8, if a" -> "7, 8 or 16, if a" |
| WORLD-520 |   | "rules version is 7 or 8," -> "rules version is 7, 8 or 16,"; "is 7 or 8, if a" -> "7, 8 or 16, if a" |
| WORLD-521 |   | "rules version is neither 7 nor 8, `world::check` shall" -> "rules version is none of 7, 8 and 16, `world::check` shall" |
| WORLD-524 |   | "has rules version 7 or 8," -> "has rules version 7, 8 or 16,"; "version 7 or 8, `world::mutate` shall" -> "7, 8 or 16, `world::mutate` shall" |
| WORLD-526 |   | "a rules version 7 or 8" -> "a rules version 7, 8 or 16"; "version 7 or 8 base unchanged" -> "7, 8 or 16 base unchanged" |
| WORLD-527 |   | "has rules version 7 or 8," -> "has rules version 7, 8 or 16,"; "version 7 or 8, `world::mutate` shall" -> "7, 8 or 16, `world::mutate` shall" |
| WORLD-558 |   | "rules version than 8, an unknown" -> "rules version than 8 and 16, an unknown" |
| WORLD-559 |   | "rules version 8 have in" -> "rules version 8 or 16 have in" |
| WORLD-560 |   | "rules version 8 have a" -> "rules version 8 or 16 have a" |
| WORLD-561 |   | "rules version 8 with one" -> "rules version 8 or 16 with one" |
| WORLD-584 |   | "rules version is 8, the card" -> "rules version is 8 or 16, the card" |
| WORLD-585 |   | "whose `rules_version` is not 8 has" -> "whose `rules_version` is neither 8 nor"; "is not 8 has a" -> "is neither 8 nor 16 has a" |
| WORLD-586 |   | "`rules_version` is 8 lacks a" -> "`rules_version` is 8 or 16 lacks a" |
| WORLD-587 |   | "rules version 8 has an" -> "rules version 8 or 16 has an" |
| WORLD-589 |   | "rules version is 8, and none" -> "rules version is 8 or 16, and none" |
| WORLD-590 |   | "rules version is 8, `world::check` shall" -> "rules version is 8 or 16, `world::check` shall" |
| WORLD-591 |   | "rules version is 8, if the" -> "rules version is 8 or 16, if the" |
| WORLD-592 |   | "rules version is not 8, `world::check` shall" -> "rules version is neither 8 nor 16, `world::check` shall" |
| WORLD-596 |   | "rules version 8 base unchanged" -> "rules version 8 or 16 base unchanged" |

### Proof

| Line | Mark | Before -> after |
|---|---|---|
| PROOF-575 |   | "3, 4, 5, 7 or 8." -> "3, 4, 5, 7, 8 or 16."; "5, 7 or 8." -> "7, 8 or 16." |
| PROOF-577 |   | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, then `card-year`" -> "7, 8 and 16, then `card-year`" |
| PROOF-646 |   | "3, 4, 5, 7 or 8" -> "3, 4, 5, 7, 8 or 16"; "5, 7 or 8 and is" -> "7, 8 or 16 and is" |
| PROOF-666 |   | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, also one" -> "7, 8 and 16, also one" |
| PROOF-597 |   | "3, 4, 5, 7 and 8," -> "3, 4, 5, 7, 8 and 16,"; "5, 7 and 8, then it" -> "7, 8 and 16, then it" |
| PROOF-1319 |   | "rules version than 7 and 8," -> "rules version than 7, 8 and 16,"; "than 7 and 8, whatever stream" -> "7, 8 and 16, whatever stream" |
| PROOF-1375 |   | "rules version than 8, whatever stream" -> "rules version than 8 and 16, whatever stream" |
| PROOF-1377 |   | "is 8 or higher, `card-year report" -> "is 8 or higher and `offers_per_account` is not 1, `card-year report" |
| PROOF-1378 |   | "is 8 or higher, `card-year report" -> "is 8 or higher and `offers_per_account` is not 1, `card-year report" |
| PROOF-1395 |   | "is 8 or higher, when the" -> "is 8 or higher and `offers_per_account` is not 1, when the" |
| PROOF-1396 |   | "is 8 or higher, when the" -> "is 8 or higher and `offers_per_account` is not 1, when the" |
| PROOF-1398 |   | "is 8 or higher, the invariant" -> "is 8 or higher and `offers_per_account` is not 1, the invariant" |

### Fix round

| Line | Mark | Before -> after |
|---|---|---|
| RULES-SETTLE-039 | x | "`APPROVAL.flags` to 2 (`OVER_CLEARED` alone)" -> the same with ", bit 4 (`IN_OFFER`) aside where the run parameter `OFFERS` is 1" |
| RULES-SETTLE-042, -044 | x | "to 1 (`NO_APPROVAL` alone)" -> with the same addition |
| RULES-LIFE-079 |   | "`APPROVAL.settled_s` … unchanged" -> with ", bit 4 (`IN_OFFER`) of `flags` aside where the run parameter `OFFERS` is 1" |
| ENGINE-TICK-039 |   | "§7 give in their order" -> with ", bit 4 of `flags` aside where `OFFERS` is 1" |
| ENGINE-TICK-047, -050 |   | "Where `R` is 8 or higher," -> "Where `R` is 8 or higher and `OFFERS` is not 1," |
| ENGINE-TICK-048 |   | "for a charged account with" -> "for a charged account without a running offer, with" |
| PROOF-186 | x | "or when an approval has a flag set." -> with ", bit 4 (`IN_OFFER`) aside where the manifest gives `offers_per_account` 1" |
| PROOF-1194 |   | "and as the last entry of the line `flags`" -> "and, where the manifest does not give `offers_per_account` 1, as the last entry of the line `flags`" |
| WORLD-304 | x | "any number above 7" -> "every number from 9 to 15 and any number above 16" |
