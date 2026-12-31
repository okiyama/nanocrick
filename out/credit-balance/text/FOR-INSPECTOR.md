# Rules version 14, payout of a credit balance and take-back of a refund: for the inspector

Branch `cc/v14-text`, base `cc/v9-text` at `c9e66137`, head `14b43681`, not pushed. Worktree `/home/julian/Projects/nanocrick-v14-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/credit-balance/`. Source: `decisions/credit-balance.md` on `cc/sk-credit-balance` at `09e3536f`, with its review and revision. Amounts in cents.

## First: where my reading differs from the rulings or from the source

1. **The rulings page says that a credit made of a payment that can still return is not paid out. The payments draft does not do that.** At `6384f698` it takes held money off the *room*, so up to one credit limit of such money is paid. Case: 99,999,999 are paid in to an account with a limit of 50,000 that owes nothing; a payout is asked for; 50,000 go out; the payment returns; 50,000 are owed. The design (§14.2) states this and says what the other choice takes. Two sentences of version 14 hold only until that version lands: "a payout causes no late fee" and VC12.
2. **The one open hole is wider than the rulings page says.** It names a purchase charged *after its hold has ended*. A hold that the merchant reverses, a charge above its approval and a charge without one do the same, and with a reversal nobody has to wait (design §9, rows 9 to 11; CB16, CB17). VC9 states the one sentence that covers them: what an account owes beyond its limit was charged without a hold that covered it, or is a late fee.
3. **What a payout adds to what one account can draw in a year.** 229,600,000 on one account when holds run out, with and without a payout. When a merchant reverses each hold and `N` is 1,024 it does add something: 5,222,400,000 with a payout or a take-back, 5,217,400,000 without (CB70). The hole is there in version 7 already.
4. **A credit that arises between the payout and the seventh business day is not paid** (CB44). The draft read the regulation's comment as "the amount of the payout day". The comment says the day on which the refund *has to be made*, which is the seventh business day. Fork 1.
5. **The manual lets a merchant take back the amount of the *purchase*, or less.** The draft and the rulings say the whole amount of the refund. They are the same only when a purchase was refunded in full. Its day zero is the day of the clearing, ours the day of the credit. Kept as ruled, listed as departures (design §12.1). Fork 2.
6. **A fault in the draft.** With `PAYOUT_DAYS` 0, which its range allows, a request made on the evening before the first day has a pay day that no step closes. It waits for ever and blocks the account's only place. Repaired: the request ends on the first closed day *at or after* its pay day (CB56).
7. Six statements are 151 to 184 days, not 152 to 184: the draft looked at 2028 alone. Still never more than six calendar months, over all start days of 2028 to 2031.

## Fix round, 31 December 2026

Answers `text-inspect/INSPECT.md`. **No rule changed**, no older example, no model and none of the 120 older vectors. Two commits: `caef7452` (older lines) and the head named at the top. Each finding was checked before it was taken. None was refused whole; a part of finding 7 was.

**Two errors in my lines that nobody had found.** The new check of finding 16 showed them at its first run: five lines gave `AUTH.credit_limit` as `i64` (it is `u32`; bytes 28 to 31 are `holds_window`), and `PAYOUT-089` put `APPROVAL.flags` at byte 49 (it is 50). An oracle written from those lines would have been wrong. Corrected in `PAYOUT-037`, `-085`, `-086`, `-089`, `-124`.

### 1. Older lines against version 14

| | Lines |
|---|---|
| judged by script on the tables of the examples (`old_lines_v14.py`) | 218 of the rules leaf, 12,942,455 tests on 77 examples; 216 of them among the 318 without a bound |
| read by eye | all 1,740 `[x]` lines without an upper bound: 1,503 whole, 237 in part (rules 37, engine 9, world 11, proof 180: the first part of a long line), 0 unread |
| read besides | the other 276 older `[x]` lines; the older `[ ]` lines of engine (103) and world (218). Of the older `[ ]` lines of rules and proof only those with a version in them (150) |

Thin in the script, fewer than five tests: `LIFE-022`, `-024`, `STMT-026`, `-042`, `-043`, `-061`, `AUTH-019`, `-021`, `-056`, `-057`, `WIRE-019`, `-096`.

False or incomplete at 14, all bounded and with a form for 14:

- **Rules:** `STMT-015` (bounded at 13; `PAYOUT-097`, `-098`), `WIRE-017` (names the three stored stamps), `WIRE-020` (excepts `PAYOUT_REQUEST`).
- **Engine:** `RUN-004` (+ `F`, `PAYOUT_DAYS`, `PAYOUT_CYCLES`), `TICK-001`, `TICK-031`.
- **World:** `WORLD-005`, `-007`, `-068`, `-100`, `-127`, `-216`, `-287`, `-304`, `-506`, `-521`; forms that were missing for `-165` and `-515` and for W11 of a request: `WORLD-697` to `-699`.
- **Design sentences** of finding 15 and the paragraph of definitions in `world-specs.md`.

Not mine and left: `PROOF-642` reads oddly.

### 2. The yearly figure

By hand: an approval takes at most limit and credit, 5,100,000. Owed is what was charged, less 5,000,000 paid in, plus what was paid out or taken back, and that is never more than what came in (VC12). So the bound is `N × 5,100,000`: 20,400,000 with 4 approvals, **5,222,400,000** with 1,024, of which 5,000,000 are cash in hand. Without a payout 15,400,000 and 5,217,400,000. An accepted take-back does the same as a payout. New example **CB70**; `credit_check.py cash` plays all three on both models. The holds that run out (229,600,000) and the merchant alone do not grow. Design §9 states the bound and that the figures grow with the credit. **Item 3 at the top of this page was wrong and is corrected.**

### 3. Edge audit and splits

`PAYOUT-084` has the formula `max(START_DAY, received_day + PAYOUT_DAYS)`, and its two conditions for a clean barrier are lines of their own.

31 more lines, every eighth from the eighth, none of them in the inspector's sample: `PAYOUT-008` to `-096`, `TICK-050`, `SETTLE-106`, `RUN-251`, `WORLD-631` to `-695`, `PROOF-1436` to `-1484`. I read my own text, so a second reader may find more. Six could be read in two ways:

| Line | Two readings | Now |
|---|---|---|
| `PAYOUT-096` | which slot is named when two neighbours are too close | the higher place |
| `PAYOUT-088` | `PAID_SINCE` with only earlier payouts: forbidden or free | free, as CB47 needs (`PAYOUT-128`) |
| `WORLD-631` | the other settings beside `payout_cycles` 2 | each at a bound |
| `WORLD-679` | "the next TICK" | the first that follows the request |
| `WORLD-695` | either sign would do for either kind | one line for each kind (`-706`) |
| `PROOF-1484` | each example on its mutant, or on both | on both |

Outside the sample: `WORLD-688` says that `x` is the day of the refund; `WORLD-687` says which draw gives which reason; `PROOF-1435` left open which of two payouts of one day comes first; `PROOF-1472` tied three skipped names to one condition. Open and without effect: `TICK-050` asks for no panic on any content and no line says what `ended` gives at its largest value.

**Splits.** A line is split when its parts have different triggers or slots, or can fail without the same test seeing it. A slot layout (`PAYOUT-024` to `-027`), the fields that one write puts into one slot, and the order of a step (`-036`) stay one line. 54 lines were added since the inspection, all from the next free numbers: `PAYOUT-038` is one line to accept and six to refuse, `PAYOUT-087` four, `-081`, `-082`, `-068` three or four. The names "first half" and "second half" of VC4 are gone.

### 4. Fork 1, both views

The working reading is unchanged: refused after any payout. The other: refused only when the account would end over its limit. The case table is in design §17, question 3, and the decision document now gives the reason for the choice.

Counted on 300 hostile streams (`fork1_prices.py` in this folder), only take-backs that are whole, in time and with a reason:

| After a payout | Take-backs | Amount |
|---|---|---|
| over the limit: refused in both views | 87 | 607,633,498 |
| within the limit: **the merchant loses it in the working reading** | 91 | 55,067,752, median 30,000 |
| the same in the other view: **the cardholder owes it** | — | at most 99,999 on one account, the limit being 100,000 |

40 edits of kind 90 on `credits` (12 accounts) give 12 such take-backs for 54,247, median 5,362, none over the limit. All amounts are invented; the shares say nothing about real merchants. Both views refuse the 5,000,000 that are paid out and then taken back. The price of the working reading in one case: 1 cent paid out blocks a take-back of 50,000.

### 5. Open question: charges after their hold has ended

- **Smallest case, CB16.** Limit 100,000. 5,000,000 are paid in, a purchase of 5,000,000 is approved, its hold ends, 5,000,000 are paid out, the purchase is charged: 5,000,000 owed.
- **Honest case.** 150,000 paid in advance for a stay, charged on the fifteenth day: 150,000 in hand and 150,000 owed, with the late fee 152,500. Without the payout nothing.
- **This text today:** pays what the holds leave free, posts the charge in full by version 4, and says that the charge is where it has to be closed.
- **`cc/cb-text` at `ad75ea3f`, `chargebacks-design.md` §5.2, today:** plays the same case, finds the account in good standing, so the issuer has to accept the charge, and says: "That is for the rules of credit balances to prevent."
- **So nobody closes it.** It needs an owner before either area is built. Nothing was designed here (design §17, question 5).

### 6. The other findings

| Finding | Done |
|---|---|
| 1 to 3, 8, 15, B1, B2 | part 1 |
| 4, 5, 6 | part 3; "13 or lower" in all three places |
| 7 | CB71: a payout marks a refund whose take-back was refused (`marks` 24), a new misreading and a row in proof design §19.8. The second planted error does not do what its name says: a program that takes the room of the last step breaks 44 of the older examples. What was planted is a room of 0 at 10,000,000 or more on hold. CB72 catches that too; no mutant for it |
| 9 | the sentence in world design §17.7 says what can differ |
| 10 | "satisfy every invariant **on the example named**", in design §11 and proof design §19.4 |
| 11 | both figures in the decision document, with their condition |
| 12 | part 5 |
| 13, 14 | row 14 names the take-back; §14.2 has both conditions of `CHARGEBACK-117` |
| 16 | `credit_prose.py` compares every field, width and byte in the PAYOUT lines and in design §5 with the model, and 22 sentences with what the models give. It does not read the grammar of a line |
| 17 | the set `credits` has `seed = 2`. Asked and paid 16, without a request 8, in vain 15, less than the credit of the day 7, more 6; the smallest row is 6 instead of 1. Checked with seeds 1 to 5 and with 60 accounts: every row is filled in each |
| §5 | questions 6 and 7 in design §17 |
| §6 | 1026.25(a) read, on a law school's copy of the regulation: the two years are there. 1026.12(e)(2) added, 2.13.2 completed |

### 7. Section numbers, house rules, tenets

- Design sentences of §1 to §8 carry the section of the regulation or their `HR-C` id. **HR-C13 is new**, a name for a choice that was already there: a take-back leaves refunds credited before it alone.
- `card-year-design.md` §9: **one sentence changed.** Places of refunds and payouts are allocated in advance like approvals. For a year that is 64 slots an account, most of them empty. The other two rows: no change. Version 14 adds no commit and about 6% to the table that each commit hashes, and `long` runs no version 14 stream.

### 8. For the last join

- **`cc/v9-text` `0a0e6de1`.** Conflicts in six files. `WORLD-624`, `TICK-048`, `TICK-049` are taken there, so mine move. `REFUND-083`, *left after refunds*, has to be named beside `T` and `T_new` in `PAYOUT-043`. REFUND `28..32` is held for chargebacks: take that table from there.
- **Announcement of a refund is dropped** (`ALLOCATION.md`): REFUND `20..28` and `60..64` are mine without contest.
- **Disputes `df5829d6`.** RD3 is 80,000; after a take-back before the due day the full balance needs 120,000, and one example should say so. RD4: the claim is gone when the refund is taken back. A surplus a refund took has to be given back by its take-back (60,000, 30,000, 40,000: 10,000). VC12 becomes false with credits granted in a dispute.
- **Statement `eeabad44`.** Its §13 calls a refund of a credit balance a credit; it is a debit, and so is a take-back. `PAGE-049` gives a late fee back: a term for VC12 and for `PAYOUT-065`.
- **Changes `e416ff03`.** L21 pays 5,000 and L22 100,000 where version 14 pays 0. `PAYOUT-049` needs the allowance for holds that were within the old limit.
- **Payments that come back.** The rulings page has to be corrected, not the texts (fork 9).
- **Numbers.** W25, W26, mutation kinds from 80, draw concerns 17 and 18, ranks 9 and 10, engine §13, world §17, proof §19, the formula of `PAYOUT-009` and `Y`. The version table of `rules-design.md` §3.2 has rows 7, 11, 12 and 17 on the line already; mine adds 14 and 15.

### 9. More places in Rust

From the inspector, in `gym/card-year/`: `src/wire/consts.rs:6`, `src/run/inputs.rs:49-72`, `src/wire/plan.rs:180`, `tests/wire.rs:201-207` and `348-385`, `src/world/request.rs:9` and `62-64`, `src/world/gen_tests.rs:197`, `src/world/mutate/tests/payments.rs:216`, `oracle/src/state_tests.rs:859`, `tests/run-start.rs:1022`, `1040` and `1354`, `tests/world-params/holds.rs:378`. I did not open them.

### 10. Runs of this round

| Command | Result |
|---|---|
| `credit_check.py examples` | 77 of 77 on both models, 2,066 values |
| `raised`, `dropped` | 908 numbers raised, 0 not noticed; 488 rows left out, 0 not noticed, and the 5 repeats |
| `planted`, `cash` | 18 of 18; every row as stated, with the three new ones |
| `misreadings`, the new one alone | shows on 23 of 32 streams and breaks CB71; VC8 reports it |
| `write 123`, `vectors` | 123 vectors, 145,790 records, 0 differences. The three new examples are added |
| `credit_world.py`, `attacks` | `refunds` at version 14 as at version 9, 8,966 records. `credits` with seed 2: 16,239 records, no invariant violated, both models equal, SHA-256 `1984f7d1…4d94`. All 13 mutation kinds, with every invariant holding on two accounts |
| `credit_prose.py` | right; 307 numbers raised, 0 not noticed |
| `lines_check.py`, `sections_check.py` | 3,306 lines, 308 new, none lost, none uncited, one "shall" in each; 339 references, 0 empty |

Not rerun, because no model changed: `compare`, `payer` and the other 47 misreadings. No Rust was run. The permission system refused nothing.

## What to read

`rules/credit-balance-design.md` (§7.2, §7.5, §8 and §9 first), `rules/credit-balance-examples.md` (CB1, CB10, CB16, CB17, CB22 to CB26, CB36 to CB44, CB47, CB56, CB62), `rules/credit-balance-specs.md`, `decisions/credit-balance.md`; then engine design §13, world design §17, proof design §19, each with its lines at the end of the specs file.

## What was run

At `8e963b2b`, on 30 December 2026 (what was run since is in "Fix round"), Python 3, no lock, on a machine with a load of 40 to 60, so times mean nothing. All in the worktree.

| Command (in `gym/card-year/third-model/credit-balance/`) | Result |
|---|---|
| `credit_check.py examples` | both models equal the hand-worked values on 74 of 74 sections, 1,946 values each; no invariant is violated on any example |
| `credit_check.py raised` | 855 numbers of the results raised by one, one at a time: 0 not noticed |
| `credit_check.py dropped` | 448 rows left out, one at a time: 0 not noticed. Five more rows change nothing, because they are repeats and their examples say so (CB30, CB34 twice, CB42, CB54) |
| `credit_check.py compare 120 0` and `120 1000`, each with 30 regular streams | 300 streams, 134,039 records, 23,799 barriers: 0 differences between the models, 0 violated invariants, 2,208 restarts equal, 23 streams of version 9 equal at version 14. 1,903 asked and 71 aged payouts, 172 of them with a part kept back, 812 refunds taken back, 2,479 refund slots with a refused take-back. Three payouts are larger than four bytes hold |
| `credit_check.py misreadings`, in shares | 47 planted misreadings: each shows on a stream and breaks an example. 44 ran on 36 streams. Three showed on none of them (an amount cut to four bytes, a mark by the day of the refund, a due test that forgets a refund taken back); I added the situations to the generator and ran the three again on 54 streams: 2, 28 and 1. Two more had been silent on an earlier generator and were treated the same way. One passes every invariant on the streams: a refund that was taken back still uses up its purchase |
| `credit_check.py planted` | 18 of 18 planted images report the invariant of their row and no other |
| `credit_check.py cash` | every row of design §9 that a stream can play gives the stated sums on both models, the open ones too. Rows 15 to 18 are the payer's, a run's tag and a version that does not exist yet |
| `credit_check.py payer 60` | 54 streams, each run twice under two tags, one of the two with kills: the payer that keeps both rules sends exactly what the last images hold. One that reads the live table is wrong on 22, one that forgets on 33, one that knows a payout by its slot alone on 39. One that knows it by account and day is right on all, as the design says |
| `credit_check.py write 120`, `vectors` | 120 vectors, 141,252 records, from the examples and seeded streams; 0 differences on both models. 14.2 MB; version 9 has 11.6 MB |
| `credit_world.py` | the set `refunds` made at version 14 without requests and duplicates has the bytes of version 9 (8,966 records). The set `credits`: 15,652 records, all ten situations of the floor, W24 to W26 hold, no invariant violated, both models equal. SHA-256 `f7201e9a…c37b` of the Python stream |
| `credit_world.py attacks` | the kinds 80 to 92, three targets each on 12 accounts, and one each on two or four accounts with the invariants at every barrier: they act as world design §17.5 says, and every invariant holds. It judges W24 to W26 only; what the table says of W3 to W12 is read off their definitions. It found two faults, both in the script and not in the text (the amount of a request was not judged; kind 87 stood before its CHECKPOINT; kinds 83 and 87 were tried again) |
| `credit_prose.py` | the equations, the numbers in the sentences, the wrong programs, the mutants, the planted images and the names agree with the models; 286 numbers raised by one: 0 not noticed |
| examples of versions 4, 5, 7 and 9 with their own scripts | 34 of 34, 49 of 49, 47 of 47, 62 of 62, unchanged |

Scripts in this folder: `lines_check.py` (at `8e963b2b`: 2,998 lines before, 3,247 now, 249 new; ids unique, none lost, every new line cited by a design, every cited id exists, all new lines `[ ]`, no marker changed, no network named, the 146 reworded lines are exactly those of `bound.json`) and `sections_check.py` (284 references between sections, none empty).

**The floor.** With `seed = 2` the smallest row, "grown before the pay day" (`WORLD-650`), holds by 6 payouts.

**Rust: not run.** Two test files read a design document. `tests/proof-errors.rs:164` reads the table of proof design §6.6, which I did not touch. `tests/proof-core/versions.rs:606` reads the lines of `world-specs.md` with "scale `release`": two before, two now. No `.rs`, `.toml`, `README.md` or `BREAKS.md` differs from the base.

## Claims to check

1. **No row of design §9 is missing.** The list was written before any model. The judge plays every row that a stream can show; it cannot find a row that nobody thought of.
2. **A payout causes no late fee** (design §7.7). The argument is four sentences long.
3. **Take-backs are judged before the closed days of a step** and refused by a mark, never by comparing days (CB24, CB47).
4. **The payer's two rules** (design §8). The run plays a payer against every committed image of streams with kills, and three that break a rule.
5. **The required amount goes on counting a refund that was taken back** (design §7.4). Interest needs two sums of it, one for the minimum and one for the full balance.
6. **Places.** `Y` is worked out from `PAYOUT_DAYS` and `PAYOUT_CYCLES`, so no two payouts can want one place and they never run out (design §3; VC2). Check the bound.
7. **No run changes into version 14.** `slot_count` grows; `--apply-rules` refuses it (engine design §13).
8. **Dead-letter reason.** A slot number behind version 9's table gets reason 8 there and 11 here, because it is now a PAYOUT slot (CX2, against RX2 and RX5). "Version 14 without its records equals version 9" is therefore about well-formed records and that one reason.
9. **What no check sees** (design §11), with the table of wrong programs that satisfy every invariant.

## Changed against the source, and why

- Items 4 to 7 above.
- The refund rule is that of the text of version 9, *oldest charge first*. The draft's cases with a split refund follow it (CB38, CB39).
- An accepted take-back leaves the split of the refunds credited before it alone, in the cardholder's favour (CB39). The draft did not say.
- A request with nothing to pay leaves a count, `ended`, and no slot.

### What reading the outside sources changed

| Source | Result |
|---|---|
| 12 CFR 1026.11(a), 1026.2(a)(6) and comments 11(a)-1, -2, 11(a)(2)-1, 11(a)(3)-1, -2, 25(a)-1, issue of 22 December 2026 | read as text. Item 4. No sentence about approved purchases |
| Transaction Processing Rules, 9 June 2026: 2.11.1, 2.13, 2.13.2 | read as text. Item 5. That the merchant bears a refused take-back is an inference |
| One bank's help page on refund checks | the amount can change before the check is sent; three statements without a request. Not an agreement |

## Numbers taken

`RULES-PAYOUT` 001 to 134 (own facet); `ENGINE-OPS` 095 to 099; `ENGINE-TICK` 048 to 053; `ENGINE-SETTLE` 101 to 106; `ENGINE-RUN` 244 to 251; `WORLD` 624 to 706; `PROOF` 1430 to 1495. **The four leaf ranges follow version 9's and will collide with the other areas' branches**, and so will engine §13, world §17, proof §19, W25 and W26, draw concerns 17 and 18, ranks 9 and 10 and mutation kinds 80 to 92. The branch that is brought onto the other moves.

As allotted: version 14, record kinds 14 and 15, slot kind PAYOUT, REFUND `1`, `20..28`, `51`, `60..64`, VC1 to VC12, HR-C1 to HR-C13. Nothing else claimed. REFUND `28..32` stays free for chargebacks.

## Forks taken, for Julian

Written for a specialist who has not seen the project. Each has the reading I took, which is also my recommendation. The first three are the ones to ask about first; the draft's own order was its questions 15 with 14 and 16 (fork 1 here), 3 (fork 2), 17 and 18 (fork 3).

1. **A merchant wants its refund back, but the money is gone. Who bears it?** Taken: the take-back is refused, and the merchant bears it. *Cases* (limit 1,000.00): 50,000.00 were refunded by mistake and paid out to the cardholder; charging it back would leave a debt of 50,000.00 that two people working together could make on purpose. An honest duplicate of 300.00, paid out: the merchant loses 300.00, although the cardholder could have owed it. The alternative "refuse only when the account would end over its limit" is kinder in the second case and as safe in the first. Figures in "Fix round", part 4. Rests on the manual's words that the issuer has to agree. Reversing: one condition; balances and fees change.
2. **A payout is asked for while approved purchases are not charged yet.** Taken: they are set against the unused limit, and only what goes beyond it is kept back. *Cases* (limit 1,000.00, credit 500.00): purchases of 200.00 are open: all 500.00 are paid. Purchases of 1,400.00: 100.00 are paid, and the cardholder can ask again. The regulation says "any part of the remaining credit balance", so keeping something back departs from it. Paying everything departs from nothing and lets 50,000.00 leave twice (design §7.5, first row).
3. **What must be paid by the due day after a refund was taken back?** Taken: the lower amount stays. *Cases* (statement 100.00, refund 80.00, the cardholder pays the 20.00 that are left, then the merchant takes the refund back): nothing more is due now, the 80.00 come on the next statement. The alternative charges a late fee to somebody who paid all that was asked. Price: a minimum is passed over for a month, also when it is arranged (CB40). No source was found.
4. **A credit that arises after the payout and before the seventh business day.** Taken: not paid until asked for again. *Case*: asked on Monday 3 January, paid for Saturday 8 January; 50.00 more come in on 10 January; the seventh weekday is 12 January. Paying on the seventh business day itself would cover it, needs a list of holidays, and is later for everybody.
5. **How much can a merchant take back?** Taken: exactly the refund. *Cases*: a purchase of 100.00, 40.00 refunded by mistake: 40.00 come back, though the manual speaks of the purchase or less. 110.00 refunded with shipping: 110.00, which is more than the manual allows. 400.00 refunded where 40.00 was meant: the 400.00 come back and 40.00 are refunded anew.
6. **An account that is not open is not paid,** and the request ends. No such account exists up to version 14. The area that blocks or closes accounts has to decide it again, since the regulation knows no such exception.
7. **A request with nothing to pay ends** and leaves only a count. *Case*: asked on the 3rd, the credit comes on the 20th: the cardholder has to ask again. A request that waited for a credit would be a standing order, which the comments do not ask for.
8. **Several take-backs of one refund.** Taken: the first of a day is judged, and after a refusal another may come (CB29, CB30). The alternative "the last one counts" lets a wrong second record undo a right first one.
9. **Money that can still return.** Up to one credit limit of it is paid out (item 1 at the top). *Alternative*: none of it; then somebody who overpaid by mistake waits up to 60 days. Belongs to payments completed; this text only says what follows.
10. **Late charges.** Whether a charge without a hold should be posted in full after a payout belongs to chargebacks (rows 9 to 11). Until then a credit of 50,000.00 can become a debt of 50,000.00. No area owns it: "Fix round", part 5.

The other questions of the draft were taken as it recommends: five days, six statements, one cent, one waiting request, an aged payout in full or not at all, three reasons, one day.

## Existing lines changed

162 lines are bounded or reworded, none lost, no marker changed, no id renumbered; 72 of them are `[x]` and keep it by the marker rule. They are at the end of this page, with the full text before and after in `bound.json`. Most are lists of versions that now end with 14. The others are lines "9 or higher" that stop at 13 where version 14 has its own line, and lines "9" that now say "9 or 14".

## Shared-file changes to revisit

After the merges of versions 6, 8 and 10 to 13 these sentences have to be read again, because each lists versions, kinds, slots or free bytes. A bare change of a version list from 9 to 14 is left out.

- **`card-year-design.md`**
  - after "": added "| next 'A × Y' | PAYOUT | payout of a credit balance: one place for the request that waits, the others for payouts (rules version 14) | the first at i ..."
  - after "|": added "Payout of a credit balance | simplified (version 14) | on the cardholder's request after five days, or after six statements in credit; decided and boo ..."
  - after "no authorization of the refund": added "| | Take-back of a refund by a merchant | simplified (version 14) | the whole amount, until the day after the credit, for one of three stated reasons,"
  - "no way to take one back" -> "not after a payout; the issuer is not asked"
  - after "It lands before area 8.": added "The payout of the credit balance that a refund can leave, and the take-back of a refund sent by mistake, are rules version 14 ('rules/credit-balance-d ..."
  - after "| areas 4 and 5,": added "merchant refunds"
  - "merchant refunds;" -> "their take-back;"
- **`decisions/refunds.md`**
  - "months" -> "months. It is version 14 ('credit-balance.md')"
  - "No" -> "No; from version 14 on until the day after the credit ('credit-balance.md')"
  - "duplicate." -> "duplicate and a payout of credit balances, which version 14 has ('credit-balance.md')."
  - "A payout of credit balances." -> ""
  - "- The sixth: interest is on the tree, and credit balances are common in the set 'year'." -> ""
- **`decisions/regulation-z-gaps.md`**
  - "limit" -> "limit; version 14 pays it out"
  - "A" -> "Up to version 13 a"
  - "**A, for now.** It" -> "**A below version 14**: it"
  - "so" -> "so. **B and C from version 14 on** ('credit-balance.md')"
  - "is" -> "is; version 14, specified, not built"
  - "A payout of credit balances is asked for. Merchant refunds ('../rules/refunds-design.md') make a credit balance more common, since a purchase that was ..." -> ""
  - "The refund of gap 2 is then weighed again, with the bytes that are left." -> ""
- **`engine/engine-design.md`**
  - "(§12.4)." -> "(§12.4), and version 14 'PAYOUT_DAYS' and 'PAYOUT_CYCLES', which travel as 'payout_days' and 'payout_cycles' (§13.4)."
  - "§12.4." -> "§12.4, what version 14 adds in §13.4."
  - "(§11) and" -> "(§11),"
  - after "(§11), of version 9 (§12)": added "and of version 14 (§13)"
  - "9" -> "9,"
  - "other" -> "lower one"
  - "other" -> "lower"
  - new section: ## 13. Rules Version 14
- **`proof/proof-design.md`**
  - "1|2|3|4|5|7|9'" -> "1|2|3|4|5|7|9|14'"
  - "and, for" -> "from"
  - "9," -> "9 on"
  - after "on VR1 to VR8 (§18.4)": added "and from version 14 on VC1 to VC12 (§19.4),"
  - new section: ## 19. Rules Version 14: Payouts and Take-Backs
- **`rules/refunds-design.md`**
  - after "": added "Extended by: 'credit-balance-design.md' (rules version 14, payout of a credit balance and take-back of a refund)"
  - after "until purchases use it up.": added "From version 14 on it is paid out, on request or after six statements ('credit-balance-design.md')."
  - "finds the free" -> "are version 14 ('credit-balance-design.md'). They take"
  - "(§5.1). A payout is" -> "that are free here (§5.1),"
  - "money flow" -> "slot kind"
  - "its own:" -> "their own, and a term in"
  - "V4 need a term for it." -> "V4."
  - "larger" -> "larger; version 14 closes it"
  - "message." -> "message before version 14 ('credit-balance-design.md' §7.2)."
- **`rules/refunds-specs.md`**
  - after "at version 9 as well.": added "A line here that says "'R' is 9" or "9 to 13" has a counterpart in 'credit-balance-specs.md' for 14 and higher."
  - "else." -> "else, which version 14 calls a payout."
  - after "cycle close of that day.": added "From version 14 on a refund that was taken back counts in what is left like a credited one ('PAYOUT-044')."
- **`rules/rules-design.md`**
  - "refunds)" -> "refunds), 'credit-balance-design.md' (rules version 14, payout of a credit balance and take-back of a refund)"
  - "back." -> "back, and from version 14 on the payout of a credit balance and the take-back of a refund."
  - "fee, no refund of a credit balance" -> "fee"
  - after "": added "| 14 | version 9 and 'credit-balance-design.md': a credit balance paid out on request or after six statements, and a refund that a merchant takes back ..."
  - "9'." -> "9', and "version 14" every run with 'R >= 14'."
  - "interest" -> "interest, or one of 10 to 13, which are held for other areas"
  - after "the refunds per account ('refunds-design.md'": added "§3), and version 14 two, 'PAYOUT_DAYS' and 'PAYOUT_CYCLES' ('credit-balance-design.md'"
  - after "F' REFUND slots follow ('refunds-design.md'": added "§3), and in version 14 'A × Y' PAYOUT slots after them ('credit-balance-design.md'"
  - after "C + N + F)',": added "in version 14 '1 + A × (2 + C + N + F + Y)',"
  - after "(version 9) is in 'refunds-design.md'": added "§4, those of a 'PAYOUT_REQUEST' and a 'REFUND_TAKE_BACK' (version 14) are in 'credit-balance-design.md'"
  - "11." -> "11, or, in version 14, 14 or 15."
  - after "to satisfy is in 'refunds-design.md'": added "§4, and what the two kinds of version 14 have to is in 'credit-balance-design.md'"
  - after "9 is in 'refunds-design.md' §5.1.": added "What version 14 adds to it, and the PAYOUT slot, are in 'credit-balance-design.md' §5."
  - after "(version 9) is in 'refunds-design.md'": added "§6, those of version 14 are in 'credit-balance-design.md'"
  - "7 and" -> "7,"
  - "9." -> "9 and 'credit-balance-design.md' §7 in version 14."
  - "9." -> "9, and those that 'credit-balance-design.md' §6 names in version 14."
  - "do not exist:" -> "exist from version 14 on, where they are called payouts ('credit-balance-design.md'). Below it"
  - after "": added "- **VC1 to VC12** belong to version 14 and are stated in 'credit-balance-design.md' §10, with ten invariants of lower versions in the form of that ver ..."
  - after "": added "- **Requests for a payout and take-backs.** Only a version 14 stream has them; their properties are in 'credit-balance-design.md' §13."
  - "'refunds-examples.md'." -> "'refunds-examples.md', those of version 14 in 'credit-balance-examples.md'."
  - "65,535" -> "65,535; in version 14 'PAYOUT_DAYS' 0 to 6 and 'PAYOUT_CYCLES' 0 or 2 to 255"
  - "'REFUND'" -> "'REFUND', 14 'PAYOUT_REQUEST', 15 'REFUND_TAKE_BACK'"
  - "refunds" -> "refunds; 14, with these, the payout of a credit balance and the take-back of a refund"
  - "refunded." -> "refunded below version 14."
  - after "refunded below version 14. Departs": added "there"
  - "refunds." -> "refunds; version 14 pays the balance out ('credit-balance-design.md' §12)."
  - "fees, refund of a credit balance)" -> "fees)"
  - after "(a)(2) and (a)(3) are modelled": added "from version 14 on"
  - after "": added "| 'PAYOUT' | 'credit-balance-design.md': all of version 14, with V2, V3, V4, V13, V20, V24, V25, VR1, VR7 and VR8 in the form of that version and VC1  ..."
  - after "3. Whether": added "interest, once it has landed, changes when"
  - "that has stood for more than six months should be refunded, as 12 CFR 1026.11(a)(3) asks, once interest has landed ('../decisions/regulation-z-gaps.md ..." -> "is paid out ('credit-balance-design.md' §14.2)."
  - after "": added "- 'credit-balance-design.md': payout of a credit balance and take-back of a refund"
- **`rules/rules-specs.md`**
  - after "": added "**Rules version 14.** The lines of what version 14 adds, payouts of a credit balance and take-backs of a refund, are in 'credit-balance-specs.md'. A l ..."
- **`world/world-design.md`**
  - after "": added "**Version 14 adds two kinds of record,** the request for a payout and the take-back of a refund, and the slots of payouts. All that this leaf has of t ..."
  - "(§16.5);" -> "(§16.5), and version 14 thirteen more (§17.5);"
  - after "version 7 stream, version 9": added "stream, version 14"
  - "9; 7" -> "14; 7, 9"
  - "9; 9." -> "14; 9 or 14; 14."
  - after "": added "- 'credits': a small version 14 world in which credit balances are paid out and refunds are taken back (§17.1)."
  - "§15.1" -> "§15.1, §16.1"
  - "§16.1" -> "§17.1"
  - "(§16.2)." -> "(§16.2); - the set 'credits', and the set with every mutation kind of rules version 14 applied once (§17.2)."
  - after "": added "| 9 | Request for a payout (§17.2) | PAYOUT slot id | | 10 | Take-back of a refund (§17.2) | REFUND slot id |"
  - "(§16.3)." -> "(§16.3), and a version 14 manifest eleven more (§17.3)."
  - "§15.1" -> "§15.1, §16.1"
  - "§16.1" -> "§17.1"
  - "not 9," -> "neither 9 nor 14,"
  - after "and a 'refunds_most_per_account' above 'refunds_per_account';": added "- a line of the version 14 additions (§17.3) when 'rules_version' is not 14, and the lack of one when it is;"
  - "(§16.3)," -> "(§16.3) and at 14 on to 'refund_take_back_permille' (§17.3),"
  - "11" -> "11, with 14 also 14 and 15"
  - "(§16.6)." -> "(§16.6), version 14 the requests, the take-backs and the PAYOUT slots (§17.6)."
  - "and at" -> "from"
  - after "and reversals (§15.6) from 9": added "on"
  - "(§16.6)," -> "(§16.6) and at 14 those of payouts (§17.6),"
  - "§15.1" -> "§15.1, §16.1"
  - "§16.1" -> "§17.1"
  - after "14 without those of §16.1,": added "one of version 14 without those of §17.1,"
  - "9, and" -> "14,"
  - "9." -> "9 or 14, and the version 14 additions exactly when it is 14."
  - new section: ## 17. Rules Version 14

- `refunds-specs.md` and the leaves: lines that end at 13 name versions that this base does not have. Where 10 to 13 change the same line, the merge needs the union, and mine begins at 14.
- `RUN-250`, `RUN-251` and the version lists of the new lines leave out 6, 8 and 10 to 13, which this base refuses.

## For the builders

Found by a search for the numbers, so perhaps not all.

- `tests/run-start.rs:1513` writes `rules_version = 9` and expects a refusal; it breaks on the day version 9 is accepted, and its replacement must not be 14.
- `SlotKind::ALL` and `SlotId` need two more entries: `PayoutRequest` and `Payout`, both named `PAYOUT` in the rules, because the two places have different owners and fields. `slot_count_of` gets a factor `Y`.
- The oracle's `Params` get `payout_days` and `payout_cycles`.
- An oracle built from the examples should be run on `vectors.json` as well.

## Not verified

- Nothing of version 14 has been run in Rust, and versions 7 and 9 under it are texts too.
- Versions 6, 8 and 10 to 13 beside it: design §14.2 states what each needs. No pair was run, because none of their models is on this base.
- The generator's rates (requests, duplicates, take-backs) are invented.
- The regulation's "good faith effort" and state law on unclaimed money are outside the world.

## The bounded lines

- ENGINE-TICK-001 [x]: "When the" -> "Where `R` is 3 or lower, when the"; "`R` is 3 or higher, the" -> "`R` is 3, the"
- ENGINE-TICK-031 [x]: "4 or higher, when" -> "4 or 5, when"; "constants, `HOLD_DAYS` included; for" -> "constants, `HOLD_DAYS` included, bytes `42..44` of AUTH slots excepted where `R` is 5; for"
- ENGINE-RUN-144 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, `Options::apply_version`" -> "9 or 14, `Options::apply_version`"
- ENGINE-RUN-145 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- ENGINE-RUN-146 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- ENGINE-RUN-148 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- ENGINE-RUN-004 [x]: "`LATE_FEE_REPEAT`, `HOLD_DAYS`, `C`" -> "`LATE_FEE_REPEAT`, `HOLD_DAYS`, `F`, `PAYOUT_DAYS`, `PAYOUT_CYCLES`, `C`"
- ENGINE-RUN-036 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- ENGINE-RUN-228 [ ]: "with `R` 7 or" -> "with `R` 7, 9 or"; "7 or 9 and" -> "9 or 14 and"
- ENGINE-RUN-229 [ ]: "with `R` 7 or" -> "with `R` 7, 9 or"; "7 or 9 and" -> "9 or 14 and"
- ENGINE-OPS-091 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- ENGINE-OPS-094 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- ENGINE-TICK-044 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- ENGINE-TICK-045 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, `Settlement`" -> "9 to 13, `Settlement`"
- ENGINE-RUN-236 [ ]: "`R` 9 and" -> "`R` 9 or 14 and"
- ENGINE-RUN-238 [ ]: "is 9 and" -> "is 9 or 14 and"
- PROOF-575 [ ]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9." -> "9 or 14."
- PROOF-577 [ ]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- PROOF-646 [ ]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 and" -> "9 or 14 and"
- PROOF-666 [ ]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, also" -> "9 and 14, also"
- PROOF-597 [ ]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- PROOF-1319 [ ]: "version than 7 and" -> "version than 7, 9 and"; "7 and 9, whatever" -> "9 and 14, whatever"
- PROOF-1375 [ ]: "version than 9, whatever" -> "version than 9 and 14, whatever"
- PROOF-1377 [ ]: "version 9 whose" -> "version 9 or 14 whose"
- PROOF-1378 [ ]: "version 9 whose" -> "version 9 or 14 whose"
- PROOF-1380 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, `card-year" -> "9 to 13, `card-year"
- PROOF-1381 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, `card-year" -> "9 to 13, `card-year"
- PROOF-1417 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- RULES-REFUND-008 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- RULES-REFUND-012 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, if" -> "9 to 13, if"
- RULES-REFUND-020 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- RULES-REFUND-021 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- RULES-REFUND-028 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-034 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-045 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- RULES-REFUND-054 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-055 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-056 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-059 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-062 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-063 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-064 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-065 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-066 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-067 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-068 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-074 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-075 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-REFUND-078 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, when" -> "9 to 13, when"
- RULES-WIRE-124 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- RULES-WIRE-013 [ ]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9), in" -> "9 or 14), in"
- RULES-WIRE-017 [x]: "record, and `APPROVAL.request_s`" -> "record, and the stored second of the slot it addresses: `APPROVAL.request_s`"; "at byte 8) and `APPROVAL.clearing_s`" -> "at byte 8), `APPROVAL.clearing_s`"; "byte 20) of the" -> "byte 20) or, where the"; "of the slot it" -> "where the run parameter"; "the slot it addresses." -> "the run parameter `R`"; "slot it addresses." -> "run parameter `R` is 9 or higher, `REFUND.refund_s` (`u32` at byte 12) or, where `R` is 14 or higher, `REFUND.take_back_s` (`u32` at byte 20) or `PAYOUT.request_s` (`u32` at byte 4)."
- RULES-WIRE-020 [x]: "or higher) as" -> "or higher) and a `PAYOUT_REQUEST` (`category_code` 14, which exists where `R` is 14 or higher) as"
- RULES-STMT-015 [x]: "When a" -> "Where the run parameter `R` is 13 or lower, when a"
- WORLD-005 [x]: "§2.6, §2.7, §15.1 or" -> "§2.6, §2.7, §15.1, §16.1 or"; "§15.1 or §16.1 the" -> "§16.1 or §17.1 the"
- WORLD-007 [x]: "If the parameters" -> "If parameters"; "of `world::generate` give" -> "of `world::generate` of rules version 7 or lower give"
- WORLD-243 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- WORLD-244 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, an" -> "9 and 14, an"
- WORLD-303 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, and" -> "9 or 14, and"; "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, and" -> "9 or 14, and"; "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, and" -> "9 or 14, and"
- WORLD-304 [x]: "and for 0, 6 and any" -> "and for any"; "any number above 7" -> "any number that is"; "number above 7 an" -> "number that is none of 1 to 5, 7, 9 and 14 an"
- WORLD-305 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, then" -> "9 and 14, then"
- WORLD-344 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, an" -> "9 and 14, an"
- WORLD-345 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 parameters" -> "9 or 14 parameters"
- WORLD-346 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 parameters" -> "9 or 14 parameters"
- WORLD-374 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, an" -> "9 and 14, an"
- WORLD-375 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 parameters" -> "9 or 14 parameters"
- WORLD-376 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 parameters" -> "9 or 14 parameters"
- WORLD-377 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 parameters" -> "9 or 14 parameters"
- WORLD-409 [ ]: "than 5, 7 and" -> "than 5, 7, 9 and"; "7 and 9, an" -> "9 and 14, an"
- WORLD-410 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9 have" -> "9 or 14 have"
- WORLD-411 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9 have" -> "9 or 14 have"
- WORLD-412 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9 whose" -> "9 or 14 whose"
- WORLD-068 [x]: "requests, clearings, payments) `1," -> "requests, clearings, payments and, where the rules version defines them, limits, reversals, refunds, payout requests and take-backs) `1,"
- WORLD-085 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9), or" -> "9 or 14), or"
- WORLD-088 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, and" -> "9 or 14, and"
- WORLD-091 [x]: "to 5, 7 and" -> "to 5, 7, 9 and"; "7 and 9 with" -> "9 and 14 with"
- WORLD-100 [x]: "The card" -> "Where the rules version is 7 or lower, the card"
- WORLD-216 [x]: "§2.6, §2.7, §15.1 or" -> "§2.6, §2.7, §15.1, §16.1 or"; "§15.1 or §16.1, or" -> "§16.1 or §17.1, or"
- WORLD-273 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-276 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-278 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9 has" -> "9 and 14 has"
- WORLD-279 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 lacks" -> "9 or 14 lacks"
- WORLD-358 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-359 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9 has" -> "9 and 14 has"
- WORLD-360 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 lacks" -> "9 or 14 lacks"
- WORLD-361 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 manifest" -> "9 or 14 manifest"
- WORLD-381 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-382 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-383 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9 has" -> "9 and 14 has"
- WORLD-384 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 lacks" -> "9 or 14 lacks"
- WORLD-385 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 manifest" -> "9 or 14 manifest"
- WORLD-423 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-424 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-425 [ ]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9 has" -> "9 and 14 has"
- WORLD-426 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9 lacks" -> "9 or 14 lacks"
- WORLD-427 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9 has" -> "9 or 14 has"
- WORLD-429 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, and" -> "9 or 14, and"
- WORLD-280 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9 and" -> "9 and 14 and"
- WORLD-313 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9." -> "9 and 14."
- WORLD-325 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, then" -> "9 or 14, then"
- WORLD-109 [x]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, W21" -> "9 or 14, W21"; "it is 7 or" -> "it is 7, 9 or"; "7 or 9, and" -> "9 or 14, and"; "it is 9, that" -> "it is 9 or 14, and W25 and W26 where it is 14, that"
- WORLD-113 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, if" -> "9 and 14, if"
- WORLD-121 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, if" -> "9 and 14, if"
- WORLD-127 [x]: "version is neither 7" -> "version is none of"; "is neither 7 nor" -> "is none of 7,"; "neither 7 nor 9," -> "none of 7, 9"; "7 nor 9, if" -> "of 7, 9 and 14, if"
- WORLD-128 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, if," -> "9 and 14, if,"
- WORLD-223 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, `world::check`" -> "9 and 14, `world::check`"
- WORLD-225 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, when" -> "9 and 14, when"
- WORLD-281 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 is" -> "9 or 14 is"
- WORLD-282 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-283 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-284 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, a" -> "9 or 14, a"
- WORLD-285 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, a" -> "9 or 14, a"
- WORLD-286 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, `world::check`" -> "9 and 14, `world::check`"
- WORLD-388 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, a" -> "9 or 14, a"
- WORLD-389 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, where" -> "9 and 14, where"
- WORLD-437 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, if" -> "9 or 14, if"
- WORLD-438 [ ]: "is 5, 7 or" -> "is 5, 7, 9 or"; "7 or 9, if" -> "9 or 14, if"
- WORLD-439 [ ]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9, `world::check`" -> "9 and 14, `world::check`"
- WORLD-312 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, `world::check`" -> "9 and 14, `world::check`"
- WORLD-132 [x]: "4, 5, 7 and" -> "4, 5, 7, 9 and"; "7 and 9, or" -> "9 and 14, or"
- WORLD-150 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, `payments`" -> "9 or 14, `payments`"
- WORLD-287 [x]: "but 5, in" -> "but 5, 7, 9 and 14, in"
- WORLD-289 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, `world::mutate`" -> "9 or 14, `world::mutate`"
- WORLD-445 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9, `world::mutate`" -> "9 or 14, `world::mutate`"
- WORLD-364 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 base" -> "9 or 14 base"
- WORLD-394 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9 base" -> "9 or 14 base"
- WORLD-447 [ ]: "version 5, 7 or" -> "version 5, 7, 9 or"; "7 or 9 base" -> "9 or 14 base"
- WORLD-191 [x]: "of 5, 7 and" -> "of 5, 7, 9 and"; "7 and 9 and" -> "9 and 14 and"
- WORLD-194 [x]: "4, 5, 7 or" -> "4, 5, 7, 9 or"; "7 or 9, `payments`" -> "9 or 14, `payments`"
- WORLD-469 [ ]: "version than 7 and" -> "version than 7, 9 and"; "7 and 9, an" -> "9 and 14, an"
- WORLD-470 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9 have" -> "9 or 14 have"
- WORLD-471 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9 have" -> "9 or 14 have"
- WORLD-472 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9 whose" -> "9 or 14 whose"
- WORLD-503 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-504 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, the" -> "9 or 14, the"
- WORLD-506 [ ]: "`rules_version` is neither 7" -> "`rules_version` is none of"; "is neither 7 nor" -> "is none of 7,"; "neither 7 nor 9" -> "none of 7, 9"; "nor 9 has" -> "7, 9 and 14 has"
- WORLD-507 [ ]: "`rules_version` is 7 or" -> "`rules_version` is 7, 9 or"; "7 or 9 lacks" -> "9 or 14 lacks"
- WORLD-508 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9 has" -> "9 or 14 has"
- WORLD-510 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, and" -> "9 or 14, and"
- WORLD-517 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, `world::check`" -> "9 or 14, `world::check`"
- WORLD-518 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, `world::check`" -> "9 or 14, `world::check`"
- WORLD-519 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, if" -> "9 or 14, if"
- WORLD-520 [ ]: "version is 7 or" -> "version is 7, 9 or"; "7 or 9, if" -> "9 or 14, if"
- WORLD-521 [ ]: "version is neither 7" -> "version is none of"; "is neither 7 nor" -> "is none of 7,"; "neither 7 nor 9," -> "none of 7, 9"; "7 nor 9, `world::check`" -> "of 7, 9 and 14, `world::check`"
- WORLD-524 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9, `world::mutate`" -> "9 or 14, `world::mutate`"
- WORLD-526 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9 base" -> "9 or 14 base"
- WORLD-527 [ ]: "rules version 7 or" -> "rules version 7, 9 or"; "7 or 9, `world::mutate`" -> "9 or 14, `world::mutate`"
- WORLD-554 [ ]: "version than 9, an" -> "version than 9 and 14, an"
- WORLD-555 [ ]: "version 9 have" -> "version 9 or 14 have"
- WORLD-556 [ ]: "version 9 in" -> "version 9 or 14 in"
- WORLD-557 [ ]: "If for" -> "Where the rules version is 9, if for"
- WORLD-567 [ ]: "is 9 or higher," -> "is 9 to 13,"; "9 or higher, the" -> "9 to 13, the"
- WORLD-585 [ ]: "version is 9, the" -> "version is 9 or 14, the"
- WORLD-587 [ ]: "version 9 has" -> "version 9 or 14 has"
- WORLD-588 [ ]: "`rules_version` is not 9" -> "`rules_version` is neither 9"; "not 9 has" -> "neither 9 nor 14 has"
- WORLD-589 [ ]: "is 9 lacks" -> "is 9 or 14 lacks"
- WORLD-590 [ ]: "version 9 has" -> "version 9 or 14 has"
- WORLD-591 [ ]: "version is 9, and" -> "version is 9 or 14, and"
- WORLD-597 [ ]: "version is 9, if" -> "version is 9 or 14, if"
- WORLD-599 [ ]: "version is not 9," -> "version is neither 9"; "is not 9, `world::check`" -> "is neither 9 nor 14, `world::check`"
- WORLD-602 [ ]: "rules version 9, `world::mutate`" -> "rules version 9 or 14, `world::mutate`"
- WORLD-605 [ ]: "version 9 base" -> "version 9 or 14 base"
