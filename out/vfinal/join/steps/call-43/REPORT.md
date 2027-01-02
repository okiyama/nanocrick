# Call 43 on the joined line

**State of this page: work in progress.** The texts, both joined models, the eight new examples and the entries of `BREAKS.md` are written in the worktree `~/projects/nanocrick-line` and **not committed yet**. Sections 4 (fresh runs), 6 (plants) and 7 (checks) are filled in as the runs end; what is not filled in has not been run. Everything below that names a figure has been played unless it says *by hand* or *read*.

Made from `495191fe` on `cc/line`. Documents, the two joined models, their checks. No Rust file. Not pushed.

**Words.** A *return* is a payment that the cardholder's bank sends back. A *take-back* is the merchant withdrawing a refund. A *cent-day* is one cent owed for one day; at a rate of 3,650 (36.5%), 1,000 of them are 1 cent. Amounts are cents. Short ids stand for `NC-GYM-CARD-RULES-…`. CD and PB are examples of `docs/intent/gym/card-year/rules/versions-together-examples.md`. "The reader" is the fresh reader of call 42 (`call-42-READER.md`); "finding n" is his.

## In short

1. Every bullet of item 43 is carried out in the texts and in both models. The two models, changed one after the other (B from the text), agree with the hand sheet on every case and with each other on every run: no model had to be corrected against the text.
2. **The condition that item 43 puts on `PAY-201` mends the reader's case and is wrong in another one that I built** (section 5, B-135): two payments that come back in two steps. 467 cents against the issuer in the smallest case, where the rule before had it right. I built the ruling as it is written, put the case into `payments-design.md` §19, item 7, as an open question with its price, and into `BREAKS.md` as open. It needs the owner.
3. **The 171 cents of seed 703099 are explained by `PAY-219`, with the sum** (section 3). They go the other way than the text said that `PAY-219` goes: the account with the returned payment ends 171 cents *better* than the one without. The text says so now (B-136); whether `DISP-092` should leave those cents in the other account is the owner's old question of that item.
4. Seeds 520824 and 521030 come right. Of the 3,000 seeds from 520000 they are the only two that end otherwise than before.

## 1. The rulings

| Bullet of item 43 | Done | Where | Figures |
|---|---|---|---|
| 1. `PAYOUT-146`: `posted_then`, then `refund_s`, then slot id | yes, text and both models | `PAYOUT-146`; `credit-balance-design.md` §14.1 (*Refunds of one day*) and the term "Day received"; CD24 (the reader's H1), CD25 (H1b) | CD24: `refunded` 100,000, credited 0, 100,000 owed; by number 0 / 100,000 / 0, 100,000 against the issuer. Seeds 520824 (100,000) and 521030 (10,000) right |
| 2. Lines made false by call 42 | yes | `DISP-131`, `DISP-069` (and `disputes-design.md`, twice), `PAYOUT-078` for `DISP-164`, `PAYOUT-092` (`i32`), `DISP-148`, `PAYOUT-079` (28 to 35); finding 11: `ENGINE-OPS-305` and `engine-design.md` (two sentences) | none; checked by `lines43.py` (section 4) |
| 3. Named limits of `credit-balance-design.md` §17 | yes | item 11: a table of CD20, CD26 (finding 1), CD27 (finding 3), each with case and price; the sentence about two steps within one day is gone. Item 7: the cut claim, CD28. Each example begins "**A limit, with its price**", and items 7 and 11 are marked "for the owner" and "named limit" | CD26 50,000 against the issuer; CD27 50,000 against the cardholder; CD28 60,000 against the cardholder |
| 4. `PAY-201`: only disputes opened on or after the `credited_day` of the earliest payment the step takes back | yes, text and both models; **see section 5** | `PAY-201`; `payments-design.md` §8.6 and §19, item 7; PB21 (the reader's case) | PB21: 37,131 owed on 2 April; before 36,693, 438 cents against the issuer |
| 4. The 171 cents of seed 703099 | explained, section 3 | `payments-design.md` §19, item 5 | 260,000 cent-days at 24% |
| 5. Finding 10: what each limit grows with | yes | `credit-balance-design.md` §17, items 7 and 11; `payments-design.md` §19, items 5, 6, 7; `second-rate-design.md` §17, item 10 | item 6: 15,500 cents where 500,000 are bought on 2 March. CD20, CD26, CD27 with every amount times 20: 1,000,000 each (played) |
| 6. Two plants that carry money get an example | yes | CD29 (`PAYOUT-151`, plant 2), CD30 (`PAYOUT-104`, plant 10); one sentence each in `credit-balance-design.md` §14.1 | CD29: 190,000 owed, the misreading 90,000. CD30: 100,000 owed, the misreading 70,000 |
| 6. The other six | section 6 | | |

The page has 114 examples now (CD1 to CD30, PB1 to PB21). `joined_rows.py` counts 114, and `PROOF-1511` and `proof-design.md` name the new ranges. No requirement line is new, none is gone, no byte and no number changes, so `ALLOCATION.md`, `ID-PLAN.md` and `id-plan.json` stay as they are.

## 2. Hand sheets

`HAND.md` beside this page, written before a model played the cases and before a model was changed (its last section before the two-step case was played). Every figure of it came out on both models at the first play: `joined_rows.py`, 114 examples, 1,954 values, 0 differ on model A and on model B.

| Case | By hand | Models |
|---|---|---|
| CD24, CD25 (H1, H1b) | `refunded` 100,000 after the take-back; credited 0; 100,000 owed | same |
| CD26 (finding 1) | `stays` 150,000; `refunded` 150,000 and 50,000; 50,000 owed; right 100,000 | same; without the refund 100,000 |
| CD27 (finding 3) | lapse credits 50,000; `refunded` 50,000 after the take-back; verdict credits 100,000; 100,000 owed; right 50,000 | same; without the refund 50,000 |
| CD28 (finding 8) | `disputed` 40,000; credited 40,000; 60,000 owed; second claim `state` 9; right 0 | same; without the refund 0 |
| CD29 (plant 2) | `refunded` stays 100,000; credited 0; 190,000 owed | same; planted 90,000 |
| CD30 (plant 10) | `stays` 30,000; accepted; 100,000 owed; with 70,001 bought refused | same; planted refused, 70,000 |
| PB21 (finding 4) | `marks` 0; 875,000 cent-days on 27 February; 36,015 on 2 March; 37,131 on 2 April | same |
| Finding 10 | 500,000 × 31 = 15,500,000 cent-days | 15,588,647 in the sum of the statement of 1 April, with the 70 cents of the text's case and 18 on the late fee |
| Two returns in two steps (mine) | `marks` 1 where 0 is right; forecast 37,644 against 38,111 on 2 April | same, to the cent |

## 3. The 171 cents of seed 703099

`trace.py full 703099 15` (the run as drawn) and `trace.py days 703099 15` (cut down). After the change of `PAY-201` the run with the payment that came back ends at 13,308 and the same records without that payment at 13,479. `joined_payouts.py without` puts it under `PAY-219`: model A equals the comparison account `ByDay` at every TICK after the return.

Record by record (rate 2,400, cycle day 1; day 1 is 1 January):

| Day | Record | With the payment | Without it |
|---|---|---|---|
| 1 Jan | 30,000 bought | statement 0: 30,000, due 24 Jan | same |
| 26 Jan | 40,000 paid, late | test of 24 Jan failed; −10,000 | same |
| 28, 29 Jan | 15,000 and 60,000 bought | 65,000; cycle 1 has 985,000 cent-days, 647 cents | same |
| 6 Feb | the 30,000 claimed | cycle 2 began charged: `marks` 0 | same |
| 7 Feb | 15,000 more of an earlier purchase posted | 80,647 | same |
| 17 Feb | a step that closes 15 and 16 Feb credits a refund of 20,000 first | 60,647; the sum has 65,647 × 5 + 80,647 × 8 + 60,647 × 2 = 1,094,705 | same |
| 26 Feb | 100,000 paid; 15,000 found wrong, 647 of interest back (January's grace comes back, `DISP-144`) | −55,000 | 45,000; `DISP-092` takes 15,647 × 25 off 1,701,175: **1,310,000** |
| 27 Feb | the 100,000 come back | 45,000; sum formed from the days | |
| 1 Mar | cut | 1,230,000 cent-days, **808** cents | 1,490,000 cent-days, **979** cents |

The sum formed from the days at the credit (`PAY-219`): the cycle no longer begins charged once January's grace is back, and its test of 24 February failed. So it has what is missing on the statement, 50,000 less the refund of 20,000, for the 23 days from the cut to the due day; what was bought in the cycle from its day; and what is owed after the due day: `30,000 × 23 + 15,000 × 18 + 45,000 × 2 = 1,050,000`. `DISP-092` leaves 1,310,000 in the account without the payment. The 260,000 between them are the 20,000 of the refund on the 13 days (2 to 14 February) that were closed before the step that credited it: in a cycle that begins charged a refund counts from its day, and in a cycle that is charged because its test failed what is missing counts as it stands at the due day. `260,000 × 2,400 / 3,650,000 = 171` cents (808 against 979).

So `PAY-219` explains all 171 cents, and nothing of them is `PAY-201`. But `payments-design.md` §19, item 5, said that a return "ends that favour" and that the account "loses what the stop for the whole cycle gave it". Here no stop at 0 is involved and the account *gains*: after the return it owes 171 cents less than the account to which the payment never came. Item 5 has this direction now, with the figure (B-136). That `DISP-092` leaves a refund in the days before it came, on an account with no return at all, is older than version 15; it is a question for the owner (section 9).

## 4. Fresh runs

*Not filled in yet.*

## 5. Where I had to choose, and what I found on the way

Each choice is the reading that is cheaper to take back. Nothing here is ruled.

**1. The condition of `PAY-201`, as ruled or wider (B-135, open).** Item 43: judge again "only disputes whose `opened_on` is not before the `credited_day` of the earliest payment the step takes back". Built so, in the text and in both models.

- *The case it mends* (PB21): 438 cents against the issuer before, right now.
- *The case it breaks* (`twosteps.py`, worked by hand first, then played; both models equal). 30,000 and 20,000 bought on 1 and 10 January. Payment 0, 30,000 on 20 January, in time. The 30,000 claimed on 26 January, while nothing runs: `SET_ASIDE` set. Payment 1, 15,000 on 27 January. 15,000 found wrong on the 28th. Payment 0 comes back on the 29th: the test of 24 January does not fail, since the late 15,000 cover what the credit left of the statement (`PAY-197`). Payment 1 comes back on the 30th: now the test fails, and the claim is older than *this* payment, so it keeps what it found. `SET_ASIDE` stays set; 37,644 owed on 2 April. Without both payments, with both returns in one step, and on model A without the condition: `SET_ASIDE` clear, 38,111. **467 cents for the cardholder, against the issuer** (105 on 2 February, 453 on 2 March).
- *The other reading:* the least `credited_day` of all payments of the account that have come back by now, this step's and earlier ones. Tried on a copy of model A (`since43.py`): @SINCE@
- Why the ruled one stands: it is the ruling, it is a condition of one clause in one line, and the wider reading needs nothing that the slots do not have (a returned payment keeps its `credited_day`). The case, its price and the cure are in `payments-design.md` §19, item 7; `PAY-213` says nothing there yet and does not hold in this case.

**2. The reason given for the cut claim.** Item 43 says of finding 8 that it is "not cured, because what was asked for is not kept". `DISPUTE.claim_amount` (bytes 8 to 11) keeps it. I left the limit uncured, as ruled, and gave the reasons that hold: the `disputed` of an open dispute never changes (`DISP-131`), and a second claim after a take-back would change what version 11 takes for a duplicate (`DISP-049`). If the ruling rested on the missing field, a cure is nearer than it assumed: raise `disputed` to the lesser of `claim_amount` and what is left when the refund goes. CD28: 60,000 against the cardholder either way until then.

**3. Finding 11(a), a sentence or a line.** `ENGINE-OPS-335` speaks of `OFFERS = 1`, `ENGINE-OPS-305` of `R = 15`; nothing spoke of `R = 16` with `OFFERS = 0`. I widened `ENGINE-OPS-305` ("where `R` is 15, and where `R` is 16 and `OFFERS` is 0"), as `ENGINE-TICK-203` does for settlement. The other reading is a new line beside `OPS-335`; it costs a number and says the same. 0 cents.

**4. VR1, the sum of debits (B-137, mine).** Read from the slots, the sum clause of VR1 fails on right tables (CD19, BQ3: 60,000 stay of a refund, and a later refund has a `debit` of 60,000). Read with the two refunds of `PAYOUT-144` it holds everywhere. `PAYOUT-144` says "in every line that counts refunds"; I made `PAYOUT-078` say that this sum is one of them. The other reading, a sum from the slots with `stays` added on the other side, gives the same predicate. 0 cents.

**5. `PAY-201` against DV8 (B-134, mine).** Since version 15 a return may set `SET_ASIDE` anew, and `DISP-069` and `DISP-131` said that `marks` never changes. They now leave that one bit free when a payment of the account is returned between the two barriers. The narrower reading (free only for the disputes that `PAY-201` names) needs the invariant to know cycles and tests; I took the wider, which a checker can evaluate from two tables.

**6. The new limit is named in the text without an example (B-138, item 13 of `credit-balance-design.md` §17).** The brief asks for an entry and a report. An example would state what the rules give as if it were meant; a sentence with the price is cheaper to take back.

**7. The second case of B-136 in `payments-design.md` §19, item 5.** I wrote what the drawn run shows (3,000 × 23 days) and not why `DISP-092` takes nothing off there; see section 8.

## 6. Plants

*Not filled in yet.*

## 7. Checks

*Not filled in yet.*

## 8. Not verified

*Not filled in yet.*

## 9. For the owner and his specialist

Money questions, each with its smallest case. None is decided here.

1. **Which payments decide whether a claim is judged again** (section 5, item 1). 467 cents against the issuer in the smallest case with the ruling as written; 438 against the issuer in PB21 with the rule before. The wider reading has both right in what I played.
2. **A refund that costs a dispute more than its own amount** (B-138; `credit-balance-design.md` §17, item 13). Two claims of 100,000 on 200,000 posted, a refund of 50,000, the first claim won, a refund of one cent, 200,000 more posted, the second claim won: the cardholder owes 200,000 with the cent and 150,000 without it, and taking the cent back returns one cent. What is behind it is older than take-backs: a refund raises `refunded` of each dispute by itself (`disputes-design.md`, *The refund that came first*), so 50,000 that two claims share are nobody's until a second refund fixes them. Is the 150,000 right (then a take-back must be able to credit an ended dispute, and to lower what is owed), or the 200,000 (then the account without the second refund has 50,000 too much, and that is the older effect, which the design calls "in the cardholder's favour")?
3. **The three limits of the play again** (CD20, CD26, CD27; 50,000 each, 1,000,000 with every amount times 20) and **the cut claim** (CD28, 60,000 against the cardholder): one field on the DISPUTE slot cures the first three; the fourth needs `disputed` to rise or a second claim to be allowed.
4. **`DISP-092` against the sum from the days** (`payments-design.md` §19, item 5). It now goes both ways. Against the account with the return: up to 761 cents in the reader's 6,000 runs, 260 in mine. For it: 171 cents (seed 703099, a refund on 13 closed days) and 45 (seed 4380578). In both of the latter the account *without* any return is the one that pays more than a sum formed from its days. That is a question about `DISP-092` on every disputed account, not about returns.
5. **The fee charged again on a cut statement** (`payments-design.md` §19, item 6): as built, 15,500 cents of interest on 500,000 bought the day after, also when the statement is then paid in full and in time (played: 15,518 on the statement of 1 April against 0).

## 10. Scripts (this folder)

`HAND.md`; `text.py`, `examples.py`, `text2.py`, `text3.py`, `text4.py`, `breaks43.py` (the edits, each applies once, in this order, to a tree at `495191fe`; the two models and `joined_misread.py` were edited by hand); `rh.py` (helpers, the author's of call 42); `lines43.py` (DV8, VR1, VR7, VC10 as predicates; `self`), `lines_rows.py` (on the examples; `OLD=1` for the lines as they stood); `fresh43.py`, `dense43.py`, `cure43.py` (fresh runs; the cause of a wrong run by a copy of model A that knows what the slots do not tell); `rdense.py`, `rlate.py`, `cured.py`, `trace.py` (the reader's, with the strings of the code as it is now; `rlate.py old`, `trace.py full` and `days` are mine); `twosteps.py` (section 5); `scale43.py` (what the limits grow with); `plants43.py`; `checks43.sh`. Each needs `JOINED` set to `gym/card-year/third-model/joined` of a clone.
