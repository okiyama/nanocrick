# Call 43 on the joined line

One commit on `cc/line`, made from `495191fe`: **`76e6a964`**. Documents, the two joined models, their checks, and fifteen entries in `gym/card-year/BREAKS.md`. No Rust file, no requirement number, no byte. Not pushed.

Everything below that names a figure has been played on both models unless it says *by hand*, *read*, or *on a copy*.

**Words.** A *return* is a payment that the cardholder's bank sends back. A *take-back* is the merchant withdrawing a refund. A *cent-day* is one cent owed for one day; at a rate of 3,650 (36.5%), 1,000 of them are 1 cent. Amounts are cents. Short ids stand for `NC-GYM-CARD-RULES-…`. CD and PB are examples of `docs/intent/gym/card-year/rules/versions-together-examples.md`. "The reader" is the fresh reader of call 42 (`call-42-READER.md`); "finding n" is his.

## In short

1. Every bullet of item 43 is carried out in the texts and in both models. The two models, changed one after the other (B from the text), agree with the hand sheet on every case and with each other on every fresh run in which both are played (14,600 of the 21,100: the 7,700 of `joined_payouts.one`, the 6,500 on one purchase and the 400 of `feeab.py`): no model had to be corrected against the text.
2. **The condition that item 43 puts on `PAY-201` mends the reader's case and is wrong in another one that I built** (section 5, B-135): two payments that come back in two steps. 467 cents against the issuer in the smallest case, where the rule before had it right. I built the ruling as it is written, put the case into `payments-design.md` §19, item 7, as an open question with its price, and into `BREAKS.md` as open. It needs the owner.
3. **The 171 cents of seed 703099 are explained by `PAY-219`, with the sum** (section 3). They go the other way than the text said that `PAY-219` goes: the account with the returned payment ends 171 cents *better* than the one without. The text says so now (B-136); whether `DISP-092` should leave those cents in the other account is the owner's old question of that item.
4. Seeds 520824 and 521030 come right. Of the 3,000 seeds from 520000 they are the only two that end otherwise than before.
5. **The fresh runs found one error that nobody had named** (section 4, B-138): seed 4331031, 50,000 cents against the cardholder. A refund can cost a dispute more than its own amount, and its take-back gives back at most that amount. Named in the text with its price; open. The other 12 wrong runs are all CD20, the limit named in call 42.
6. `BREAKS.md` has **B-124 to B-138**. Open: B-124 (CD26), B-126 (CD27), B-131 (CD28), B-135 (two returns in two steps), B-138. The next free number is B-139.
7. **The Rust run at the commit is queued and had not run when I handed back** (section 7). Every Python check of the lists ran at the committed tree and is as expected.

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

**The entries of `gym/card-year/BREAKS.md`** (class *rules text* throughout; no entry has a Rust test, since no Rust program has these rules).

| Entry | What | Status | Found by, seed |
|---|---|---|---|
| B-124 | finding 1: two claims won while refunds stood, more posted, a take-back (CD26) | open, named limit | the reader, by hand; no seeded run |
| B-125 | finding 2: refunds of one day by their numbers | corrected | the reader; seeds **520824**, **521030** of `rlate.py` |
| B-126 | finding 3: a late step, a lapse before the refunds of its step (CD27) | open, named limit | the reader, by hand; no seeded run |
| B-127 | finding 4: a claim from before the payment judged again | corrected for a return in one step | the reader; seed **703099** of `joined_payouts.py without` |
| B-128 | finding 5: DV8 and VR1 called right tables wrong | corrected | the reader; `lines_rows.py` with `OLD=1` names CD2, CD17, CD18, CD23 |
| B-129 | finding 6: `stays` read without its sign in `PAYOUT-092` | corrected | the reader |
| B-130 | finding 7: `DISP-148` and a term said the stamp of a refund decides nothing | corrected | the reader, `stamp.py` on CD22 |
| B-131 | finding 8: a claim that a refund had cut stays cut (CD28) | open, named limit | the reader, `cutclaim.py` |
| B-132 | finding 9: VR7 did not hold `posted_then` | corrected | the reader |
| B-133 | finding 11: two sentences of the engine pages | corrected | the reader |
| B-134 | `PAY-201` turns `SET_ASIDE`, which `DISP-069` and `DISP-131` forbade | corrected | me; `OLD=1` names PB17, PB19 |
| B-135 | two payments come back in two steps: the ruled condition of `PAY-201` is wrong there, 467 cents | **open** | me, by hand, then `twosteps.py`; no seeded run |
| B-136 | the sum from the days can be *below* that of `DISP-092`; the text said it only ends a favour | sentence added; the question stays the owner's | me; seeds **703099** (171 cents), **4380578** (45) |
| B-137 | the sum clause of VR1 read from the slots fails on right tables | corrected | me; CD19, BQ3, and 46 fresh runs |
| B-138 | a refund cost a dispute more than its own amount; `stays` is bounded by it, 50,000 cents | **open** | the fresh runs; seed **4331031** of `dense43.py late` |

Finding 10 (what a limit grows with) is no error of a rule and has no entry; it is in the text of each limit.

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

21,100 runs on seeds from 4300000 to 4395299, which no page names. Each job's output is kept in `~/projects/cy-scratch/call43.xOXn/out/` (scratch, not in NOTES).

| Runs | Script | Versions and seeds | Checked | Wrong |
|---|---|---|---|---|
| 7,700 | `fresh43.py pay` (`joined_payouts.one`) | 14: 4300000–4300599, 4301000–4302499 (2,100). 15: 4310000–4310799, 4311000–4312999 (2,800). 16: 4350000–4350299, 4351000–4351499 (800). 19: 4360000–4360299, 4361000–4361499 (800). 21: 4370000–4370399, 4371000–4371799 (1,200) | A and B equal after every TICK; a stop and a start from the table; the invariants of `joined_payouts.broken`; DV8, VR1, VR7 and VC10 as the lines now stand (`lines43.py`) at every TICK | **0**; no line named |
| 3,500 | `dense43.py dense` | 14: 4320000–4321999 a step after each record, 4322000–4323499 one step a day | A and B equal; the lines at every TICK; the balance against the same records without the refunds that were taken back | **0** |
| 3,000 | `dense43.py late` | 14: 4330000–4331999 a step after each record, 4332000–4332999 one step a day | the same | **13**, all with a step after each record; below |
| 5,100 | `fresh43.py without` (`joined_payouts.without`) | 15: 4380000–4381499, 4382000–4384499, and 4385000–4385399 with a late fee of 3,000. 21: 4387000–4387299. 16: 4388000–4388199. 19: 4389000–4389199 | model A against the same records without the payments that came back (`PAY-213`) | **0**; 13 runs under `PAY-219`, below |
| 1,000 | `again.py`, `feeab.py` (call 42's) | 15: 4340000–4340399; 21: 4341000–4341199; 15 with a fee: 4342000–4342399 | a fee charged again; A against B | **0** |
| 800 | `joined_rate.py runs`, `joined_acquirers.py` | 16: 4390000–4390299; 21: 4391000–4391199; banks: 4395000–4395299 | offers beside refunds; positions of banks | **0** |

In 5,303 of the 6,500 runs on one purchase the balance could be compared. 598 have nothing taken back, and in 599 a refund had cut a claim, so that the run without the refund has another claim; the seeded check cannot judge those, and CD28 is such a case.

**The 13 wrong runs, each read in its records cut down** (`out/024-late.txt`).

*Twelve are CD20, the named limit:* a verdict and then a refund on one day, in two steps, and the play again takes the refund first. Every one has that pair in its cut-down records, and the copy of model A that is told the order of the steps (`cure43.py`, S) ends right. All go against the issuer.

| Seed | Cents | The verdict and the refund of one day |
|---|---|---|
| 4330135 | −50,000 | day 5: verdict 0 at 01:10, refunds at 03:10 and 07:10 |
| 4330232 | −100,000 (−50,000 cut down) | day 5: verdict 1 at 05:10, refunds at 07:10 and 17:10 |
| 4330444 | −10,000 | day 4: verdict 0 at 01:10, refund at 03:10 |
| 4330480 | −50,000 | day 5: verdict 0 at 03:10, refund at 13:10 |
| 4330580 | −10,000 | day 5: verdict 1 at 01:10, refunds at 05:10 and 09:10 |
| 4330658 | −10,000 | day 5: verdict 1 at 03:10, refunds at 05:10 and 09:10 |
| 4330664 | −10,000 | day 5: verdict 1 at 05:10, two refunds at 15:10 |
| 4330672 | −10,000 | day 4: verdict 0 at 05:10, refund at 13:10 |
| 4330695 | −50,000 | day 4: verdict 1 at 03:10, refunds at 13:10 and 17:10 |
| 4330986 | −50,000 | day 4: verdict 1 at 11:10, refund at 17:10 |
| 4331494 | −50,000 | day 3: verdict 0 at 13:10, refund at 15:10 |
| 4331659 | −50,000 | day 4: verdict 1 at 07:10, refund at 17:10 |

None is CD26 or CD27: no drawn run has two verdicts before a later part with no refund after them, and the draw has no lapse.

*One has a cause that nobody had named: seed 4331031, +50,000, against the cardholder. It is B-138.* No copy of `cure43.py` ends right on it. Cut down: 200,000 posted; claims of 100,000 and of 200,000, which is cut to 100,000; a refund of 50,000; the first claim won; a refund of 10,000; 200,000 more posted; the second claim won; the 10,000 taken back. Worked by hand before `cap43.py` was played (`HAND.md`, last section but two) and played as forecast:

| | Owed | Second claim |
|---|---|---|
| the refund of 10,000 is taken back | 200,000 | `refunded` 60,000, credited 40,000, and 10,000 stay of the refund |
| it stands | 200,000 | the same, nothing stays |
| it never comes | 150,000 | `refunded` 0, credited 100,000 |
| a refund of 1 cent, taken back | 200,000 | `refunded` 50,001, credited 49,999, 1 stays |
| taken back, on a copy where what stays has no upper bound | 150,000 | 60,000 stay |

The play again finds the right figure: 60,000 are missing of the second claim. `PAYOUT-143` lets at most the refund's own amount stay. The refund of 50,000 had raised no `refunded`, because each claim alone still fits into what it left (`disputes-design.md`, *The refund that came first*: "T7 looks at each dispute by itself ... in the cardholder's favour"). The next refund, of any size, fixes what is missing then, and its take-back cannot unfix more than its amount. With one step a day the take-back of a day comes before the verdict of that day and finds the claim open, so the case needs a step between them (`cap43d.py`: four orders with one step a day, none wrong by the take-back). In the text: `credit-balance-design.md` §17, item 13, with the price and no example. The reader's plant 5 ("more can stay than the refund takes off") is this bound; no example notices it, and this case would.

**The 13 runs under `PAY-219`.** The check calls a run so when model A equals, at every TICK after the return, the comparison account whose sum at the credit is formed from the days. Read record by record (`trace.py`): 703099 (section 3), 4380578 (−45: the other direction again, by another way; `HAND.md`, last section), 4380991 (+260) and 4380023 (+101), both the direction the text gives, the stop at 0 for the whole sum. Taken by their sign and not read: 4380078 (+20), 4380961 (+98), 4381486 (0), 4382095 (+109), 4382320 (+103), 4382462 (+151), 4383118 (+59), 4383120 (+56), 4384016 (+140), 4384277 (+35).

**The lines.** `lines43.py self` plants ten kinds of wrong table and each is named; no right table of 60 runs is named. On the 136 examples and cases of version 14 or higher and on the 7,700 + 6,500 fresh runs the lines as they now stand name nothing. Read from the slots alone, the sum clause of VR1 fails on CD19 and BQ3 and on 46 of the 6,500 runs on one purchase (B-137). The lines as they stood at `495191fe` (`OLD=1`) name CD2, CD17, CD18, CD23, PB17 and PB19 (B-128, B-134).

**Seeds 520824 and 521030** (`rlate.py old 520000 3000`): played by the numbers they end 100,000 and 10,000 cents away; played as `PAYOUT-146` now says they are the same as without the refund, and no other seed of the 3,000 ends otherwise than before.

## 5. Where I had to choose, and what I found on the way

Each choice is the reading that is cheaper to take back. Nothing here is ruled.

**1. The condition of `PAY-201`, as ruled or wider (B-135, open).** Item 43: judge again "only disputes whose `opened_on` is not before the `credited_day` of the earliest payment the step takes back". Built so, in the text and in both models.

- *The case it mends* (PB21): 438 cents against the issuer before, right now.
- *The case it breaks* (`twosteps.py`, worked by hand first, then played; both models equal). 30,000 and 20,000 bought on 1 and 10 January. Payment 0, 30,000 on 20 January, in time. The 30,000 claimed on 26 January, while nothing runs: `SET_ASIDE` set. Payment 1, 15,000 on 27 January. 15,000 found wrong on the 28th. Payment 0 comes back on the 29th: the test of 24 January does not fail, since the late 15,000 cover what the credit left of the statement (`PAY-197`). Payment 1 comes back on the 30th: now the test fails, and the claim is older than *this* payment, so it keeps what it found. `SET_ASIDE` stays set; 37,644 owed on 2 April. Without both payments, with both returns in one step, and on model A without the condition: `SET_ASIDE` clear, 38,111. **467 cents for the cardholder, against the issuer** (105 on 2 February, 453 on 2 March).
- *The other reading:* the least `credited_day` of all payments of the account that have come back by now, this step's and earlier ones. Tried on a copy of model A (`since43.py`), not built: the two-step case ends at 38,111 with `SET_ASIDE` clear; PB21 has one payment, so the two readings are the same condition there; 0 wrong of 1,500 fresh runs of the `without` check (seeds 4380000 on) and of the reader's 3,300 (700000 on), with the same runs under `PAY-219` as the built models. Model B has no such copy, and I know of no case in which the wider reading is wrong; I did not look for one beyond these runs.
- Why the ruled one stands: it is the ruling, it is a condition of one clause in one line, and the wider reading needs nothing that the slots do not have (a returned payment keeps its `credited_day`). The case, its price and the cure are in `payments-design.md` §19, item 7; `PAY-213` says nothing there yet and does not hold in this case.

**2. The reason given for the cut claim.** Item 43 says of finding 8 that it is "not cured, because what was asked for is not kept". `DISPUTE.claim_amount` (bytes 8 to 11) keeps it. I left the limit uncured, as ruled, and gave the reasons that hold: the `disputed` of an open dispute never changes (`DISP-131`), and a second claim after a take-back would change what version 11 takes for a duplicate (`DISP-049`). If the ruling rested on the missing field, a cure is nearer than it assumed: raise `disputed` to the lesser of `claim_amount` and what is left when the refund goes. CD28: 60,000 against the cardholder either way until then.

**3. Finding 11(a), a sentence or a line.** `ENGINE-OPS-335` speaks of `OFFERS = 1`, `ENGINE-OPS-305` of `R = 15`; nothing spoke of `R = 16` with `OFFERS = 0`. I widened `ENGINE-OPS-305` ("where `R` is 15, and where `R` is 16 and `OFFERS` is 0"), as `ENGINE-TICK-203` does for settlement. The other reading is a new line beside `OPS-335`; it costs a number and says the same. 0 cents.

**4. VR1, the sum of debits (B-137, mine).** Read from the slots, the sum clause of VR1 fails on right tables (CD19, BQ3: 60,000 stay of a refund, and a later refund has a `debit` of 60,000). Read with the two refunds of `PAYOUT-144` it holds everywhere. `PAYOUT-144` says "in every line that counts refunds"; I made `PAYOUT-078` say that this sum is one of them. The other reading, a sum from the slots with `stays` added on the other side, gives the same predicate. 0 cents.

**5. `PAY-201` against DV8 (B-134, mine).** Since version 15 a return may set `SET_ASIDE` anew, and `DISP-069` and `DISP-131` said that `marks` never changes. They now leave that one bit free when a payment of the account is returned between the two barriers. The narrower reading (free only for the disputes that `PAY-201` names) needs the invariant to know cycles and tests; I took the wider, which a checker can evaluate from two tables.

**6. The new limit is named in the text without an example (B-138, item 13 of `credit-balance-design.md` §17).** The brief asks for an entry and a report. An example would state what the rules give as if it were meant; a sentence with the price is cheaper to take back.

**7. The second case of B-136 in `payments-design.md` §19, item 5.** I wrote what the drawn run shows (3,000 × 23 days) and not why `DISP-092` takes nothing off there; see section 8.

## 6. Plants

`plants43.py`: each misreading in a copy of a model, and every check looked at for each, not only the first: *rows* (the 114 examples and the joined cases), *cb* (`credit-balance-examples.md`; no plant is noticed there, the column is left out), 150 drawn runs each at 14 and 15 against the other model (seeds 4400000 and 4401000 on), 250 runs of the dense draw and 250 of the late draw against the other model (4402000 and 4403000 on).

**The reader's eighteen again.**

| # | Misreading | Line | Example | Drawn runs |
|---|---|---|---|---|
| 1 | verdicts before refunds on one day | `PAYOUT-146` | CD20 | dense 4402003, late 4403014 |
| 2 | the last refund alone says what is returned | `PAYOUT-151` | **CD29** (new) | none |
| 3 | a verdict credits all that is in dispute | `PAYOUT-152` | none | 14: 4400008; dense 4402037 |
| 4 | what stays of refunds that went before is forgotten | `PAYOUT-143` | none | dense 4402032 |
| 5 | more can stay than the refund takes off | `PAYOUT-143` | none | none of these; **seed 4331031 of the late draw** (section 4) |
| 6 | a refund of the day of a verdict returns nothing | `PAYOUT-151` | none | dense 4402032, late 4403018 |
| 7 | a verdict counts from the refunds of its own day too | `PAYOUT-152` | **CD26** (new) | none |
| 8 | a verdict does not look at refunds that were taken back | `PAYOUT-152` | none | none |
| 9 | `refunded` of an ended dispute keeps what it has credited | `PAYOUT-147` | CD10 | 14: 4400007; 15: 4401024; dense 4402003; late 4403000 |
| 10 | the room is judged by all that the refund took off | `PAYOUT-104` | **CD30** (new) | none |
| 11 | what stays has no part in the new money | `PAYOUT-144` | none | none of mine (the reader's `rdense` 762175 did) |
| 12 | the refunds of one day by their numbers (his twelfth was the order by time, which is the rule now; the plant is the old rule) | `PAYOUT-146` | **CD24** (new) | late 4403053 |
| 13 | interest that comes with an earlier cycle is not missing | `PAY-208` | none | 15: 4401067 |
| 14 | a claim is judged again only where the test turned | `PAY-201` | PB17 | none |
| 15 | the fee charged again goes to the payment credited last | `PAY-203` | none | none |
| 16 | the running cycle never has its test turned | `PAY-201` | PB19 | none |
| 17 | the old part is raised by all that is put on | `PAY-191` | none | none |
| 18 | the first day of a dispute is the day after the opening | `DISP-074` | OA7 | none |

**The six that item 43 asks to be listed, and what would notice each.**

| Plant | Now | What would notice it |
|---|---|---|
| 5 | noticed by no committed check | The reader wrote that it cannot bite. It can: it is the bound of B-138. The case of `cap43.py` (seed 4331031) ends at 150,000 with the plant and at 200,000 as built. An example of that limit would hold the bound in place; I wrote none, since whether the bound is right is the owner's question 2 |
| 7 | **noticed by CD26** | the new example for finding 1 |
| 8 | noticed by nothing | A refund that was taken back earlier, credited on a later day than a verdict and before a later part, and then a second take-back. CD23 with a second refund that goes would do; not worked out |
| 12 | **noticed by CD24** | it is the rule now; its opposite is the plant |
| 15 | noticed by nothing | Two payments that come back in one step after a fee was charged once, with different `credited_cycle`; PB10 with a second payment. Not worked out |
| 17 | noticed by nothing | A refund with a part of new money of which something stays, taken back at version 15 beside a returned payment. Not worked out |

**Twelve of mine, in what this call touched.**

| # | Misreading | Line | Example | Drawn runs |
|---|---|---|---|---|
| N1 | of two refunds of one day the later stamp is played first | `PAYOUT-146` | CD24 | late 4403053 |
| N2 | the stamp goes before what was posted | `PAYOUT-146` | **none** | none |
| N3 | the day of the stamp orders, not its second | `PAYOUT-146` | CD24 | late 4403053 |
| N4 | the disputes of one day are played from the highest slot down | `PAYOUT-146` | CD18 | dense 4402149 |
| N5 | a claim of the day of the payment keeps what it found (`<` for `<=`) | `PAY-201` | **none** | none |
| N6 | the payment credited last says from when claims are judged again | `PAY-201` | **none** | none; the case of `twosteps.py` with both returns in one step does (`edge43.py`: 38,111 as built, 37,644 with the plant) |
| N7 | the day on which the payment went back says from when | `PAY-201` | PB17 | none |
| N8 | an open claim is judged again whenever it was opened | `PAY-201` | **none** | none |
| N9 | a claim from before the payment is judged again (the rule before) | `PAY-201` | PB21 | none |
| N10 | model B: the refunds of one day by their numbers | `PAYOUT-146` | CD24 | late 4403053 |
| N11 | model B: a claim from before the payment is judged again | `PAY-201` | PB21 | none |
| N12 | model B: the payment credited last says from when | `PAY-201` | **none** | none; as N6, not played on B |

Five of mine are noticed by nothing that is committed: N2, N5, N6, N8, N12.

- *N6 and N12* are the words "the least `credited_day` of the group" in `PAY-201`. One example would hold them: the two-step case with both returns in one step (38,111 against 37,644, 467 cents). I did not add it, because its neighbour, the same returns in two steps, is the open question of section 5, and the example would have to be written again with the answer.
- *N5 and N8* need a claim that is older than the payment, or of its day, and still finds something else when it is judged again. By hand: for a claim before the payment's day, only the credit of a dispute can change what the claim would have found (`PAY-197`: a late payment then covers what the credit left). PB21 is that case for a claim that has ended. For an open claim (N8) and for the day itself (N5) it takes a second dispute. Not worked out.
- *N2* needs two refunds of one day whose stamps are in the other order than their steps, with a part posted between them. Not worked out.

**The committed lists** (`joined_misread.py`): model B, all 33 noticed by an example (CD24, CD29, CD30 and PB21 for the four new ones). Model A, plants 94 to 114 (those this call added, or whose code it changed): all noticed, each by an example or a stream (CD24 for the order by numbers, CD29 for the last refund alone, CD30 and CD3 for the room, PB21 for a claim from before the payment). Model A has 152 plants.

Two things I changed in that list after its first run, so that every committed plant has its example:

- *A claim is judged again at every return* was noticed by PB14 before. With my first wording of the plant (the new condition kept, only the test dropped) nothing noticed it: in PB14 the claim is older than the payment, so the new condition alone keeps it. The plant is again what it was, a program that judges every claim at every return, and PB14 notices it. The narrower misreading, one that drops the test and keeps the day, is noticed by nothing; PB14 with the payment credited on the day of the claim would do. Not worked out.
- *A claim of the day of the payment keeps what it found* (N5) I had put into the committed list. No example notices it and I could not build one without a second dispute, so it is on this page only.

## 7. Checks

All on the worktree as it was committed. The models were last changed before the first of these runs; the documents before the document checks; `joined_misread.py` and `BREAKS.md` last (what reads them ran after). One line for each check is in `~/projects/cy-scratch/call43.xOXn/out/LIST-*`.

| Check | Result |
|---|---|
| `joined_rows.py` | exit 0: model A and model B each 114 examples, 1,954 values, 0 differ; versions 18 to 21 each 0 differ. `joined_rows.py raised`: 1,049 values raised by one, 0 not noticed |
| `joined_check.py` `--read`, `cases`, `examples`, `compare`, `beside`, `raised`, `later`; `joined_hand.py`; `joined_kills.py lives 6`; `joined_rate.py lane`; `joined_least.py`; `joined_openings.py 200`, `below 200`; `joined_world.py`; `joined_acquirers.py below 200` | exit 0 each; "errors: none", "examples ok", "later ok" |
| `lines_check.py bounds` against `495191fe`, `sections_check.py` | 6,402 lines before and after; none new, lost or twice; no marker changed; one `shall` each; no network named. Ten older lines reworded, none of them `[x]`: `ENGINE-OPS-305`, `PROOF-1511`, `PAYOUT-146`, `-078`, `-079`, `-092`, `DISP-148`, `-069`, `-131`, `PAY-201` |
| `joined_vectors.py check`; `credit_check.py vectors` | 0 wrong in every folder; 123 vectors, 0 differences. **No vector file changed, so no byte of any vector differs** |
| `credit_check.py` examples, planted, dropped, payer, compare, raised, misreadings; `credit_prose.py` | exit 0; 77 of 77 examples; 908 numbers raised, 0 not noticed; 48 of 48 misreadings shown |
| Examples of `disputes/`, `payments/`, `openings/`, `second-rate/`, `acquirers/`; `disputes_refunds.py`; every `*_prose.py`; `*_docs.py lines` and `facts` of seven folders; `kinds_lines.py` | exit 0. `pay_prose.py`: 283 numbers raised, the same five not noticed as before. `pay_check.py misreadings` ends with 1, 53 of 60, as before |
| `old_lines_v18.py`, `old_lines_v19.py` | faults: 0, both |
| `joined_misread.py B` | all 33 noticed by an example |
| `joined_misread.py A 94 115` | all noticed (section 6) |
| `lines43.py self`, `lines_rows.py` | section 4 |
| Rust: `cargo test -p nc-gym-card --test proof-core --test proof-errors` | **queued, not run when this page was written.** Built at `76e6a964` with a clean tree (from nothing, 16 s, exit 0; `target/line-call-43.txt.build`). The run waits at the turnstile behind three measured runs of other lanes (two digest tables and a `cargo test` with a limit of three hours). It was started at 02:00 on 2 January, detached, with a limit of five hours on the wait, and writes `~/projects/nanocrick-line/target/line-call-43.txt`: the head, the number of changed files, the clock log's last line, the output, and `exit N end ...`. Expected: 234 and 74 passed, 2 ignored. If the file is not there after 07:00 the wait ran out: `bash rust43.sh` (this folder) is the same run |

The clock log: `back 0` in every line I looked at, from 23:07 on 1 January to 02:13 on 2 January; load between 2 and 38.

I made no `cargo clean`: it would have removed the kept outputs of call 42 in `target/`. I removed `target/debug` and `target/tmp`, which only my own build of 00:29 had made, and built again at the commit.

## 8. Not verified

- **The Rust run of section 7 had not run when I handed back.** It is queued and writes its own result. Until it has, nothing shows that the two Rust targets that read the documents still pass at `76e6a964`.
- **No Rust program has any of these rules.** Everything here is text and two Python models. The two Rust targets read documents; the form of `BREAKS.md` is checked by another target (`proof-evidence`), which this call does not run. I checked the form with a copy of that checker's rules in Python: 138 entries, every field there, every class and status one of the allowed words.
- **The two models agree; that is not the same as right.** I changed A, then wrote B's two changes from the text with A closed. Both are mine. Where both follow one sentence of mine wrongly, no check of this call would see it. The hand sheets are the only check from outside the models, and they cover the eight new examples, the two-step case, B-138 and the two traces.
- **The wider reading of `PAY-201`** was played on a copy of model A alone, on one case and 4,800 runs. Nobody looked for a case in which it is wrong.
- **Why `DISP-092` takes nothing off in seed 4380578** I did not derive from its terms (`W`, `E`, `G`). I read what both models do and that the two sums differ by 3,000 × 23. The sentence in `payments-design.md` §19, item 5, states what that run shows and no more.
- **Ten of the 13 runs under `PAY-219`** were taken by the sign of their difference and not read record by record.
- **B-138 with one step a day:** four orders of the part, the verdict and the take-back were played and none is wrong by the take-back. That the case cannot happen with one step a day I have argued from the order of a step (take-backs before verdicts) and not shown for every order.
- **CD26, CD27 and CD28 were reached by no seeded run.** They are hand-built cases, played on both models.
- **Versions 16, 19 and 21 have the fewest fresh runs** (800, 800 and 1,200 of `joined_payouts.one`; 200, 200 and 300 of `without`); the draws on one purchase (`dense43.py`) exist at version 14 only.
- **The invariants** DV8, VR1, VR7 and VC10 are checked by predicates that I wrote from the lines (`lines43.py`). No program of the repository reads these lines; a wrong predicate of mine that happens to hold would not be seen. Its self-test plants ten kinds of wrong table.
- **Step 19's reader** had not finished when this call ended. His findings, if any, meet this commit unread.
- `joined_misread.py` was changed after the lists had run (one plant restored to what it was, one removed; section 6). Plants 112 to 114 of A ran again after that, and so did the two checks that import the file, `joined_least.py` and `joined_world.py`, both exit 0.
- `joined_misread.py A` was run for plants 94 to 115 only (the ones this call added or whose code it changed) and all of B; the other plants of A were last run at step 19.

## 9. For the owner and his specialist

Money questions, each with its smallest case. None is decided here.

1. **Which payments decide whether a claim is judged again** (section 5, item 1). 467 cents against the issuer in the smallest case with the ruling as written; 438 against the issuer in PB21 with the rule before. The wider reading has both right in what I played.
2. **A refund that costs a dispute more than its own amount** (B-138; `credit-balance-design.md` §17, item 13). Two claims of 100,000 on 200,000 posted, a refund of 50,000, the first claim won, a refund of one cent, 200,000 more posted, the second claim won: the cardholder owes 200,000 with the cent and 150,000 without it, and taking the cent back returns one cent. What is behind it is older than take-backs: a refund raises `refunded` of each dispute by itself (`disputes-design.md`, *The refund that came first*), so 50,000 that two claims share are nobody's until a second refund fixes them. Is the 150,000 right (then a take-back must be able to credit an ended dispute, and to lower what is owed), or the 200,000 (then the account without the second refund has 50,000 too much, and that is the older effect, which the design calls "in the cardholder's favour")?
3. **The three limits of the play again** (CD20, CD26, CD27; 50,000 each, 1,000,000 with every amount times 20) and **the cut claim** (CD28, 60,000 against the cardholder): one field on the DISPUTE slot cures the first three; the fourth needs `disputed` to rise or a second claim to be allowed.
4. **`DISP-092` against the sum from the days** (`payments-design.md` §19, item 5). It now goes both ways. Against the account with the return: up to 761 cents in the reader's 6,000 runs, 260 in mine. For it: 171 cents (seed 703099, a refund on 13 closed days) and 45 (seed 4380578). In both of the latter the account *without* any return is the one that pays more than a sum formed from its days. That is a question about `DISP-092` on every disputed account, not about returns.
5. **The fee charged again on a cut statement** (`payments-design.md` §19, item 6): as built, 15,500 cents of interest on 500,000 bought the day after, also when the statement is then paid in full and in time (played: 15,518 on the statement of 1 April against 0).

## 10. Scripts (this folder)

Each needs `JOINED` set to `gym/card-year/third-model/joined` of a clone.

| Script | What |
|---|---|
| `HAND.md` | the hand sheets, each written before its case was played |
| `text.py`, `examples.py`, `text2.py` to `text6.py`, `breaks43.py` with `fill43.json` | the edits to the documents and to `BREAKS.md`. Each applies once, in this order, to a tree at `495191fe`. The two models, `joined_misread.py` and the count in `joined_rows.py` were edited by hand |
| `state43.py` | the changes to `STATE.md` |
| `rh.py` | helpers (the author's of call 42) |
| `lines43.py`, `lines_rows.py` | DV8, VR1, VR7 and VC10 as predicates on a table of model A (`self` plants wrong tables); the same on every example (`OLD=1`: the lines as they stood) |
| `fresh43.py`, `dense43.py`, `cure43.py` | the fresh runs; the cause of a wrong run, by copies of model A that are told what the slots do not keep |
| `cap43.py`, `cap43d.py` | B-138: the smallest case with the refund taken back, standing and never sent; the same with one step a day |
| `twosteps.py`, `since43.py`, `edge43.py` | B-135: the case; the wider reading on a copy of model A; the plant N6 on the case with both returns in one step |
| `trace.py`, `rdense.py`, `rlate.py`, `cured.py` | the reader's, with the strings of the code as it is now. `trace.py full` and `days`, `rlate.py old` are mine |
| `scale43.py` | what the named limits grow with; the fee charged again with 500,000 bought the day after |
| `plants43.py` | the 18 and the 12 plants |
| `checks43.sh` | the check lists of section 7 |

The outputs are in `~/projects/cy-scratch/call43.xOXn/out/` on the main PC. That folder is scratch; nothing in NOTES depends on it but the seeds, which are all in this page.
