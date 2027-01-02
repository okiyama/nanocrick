# Call 45: report

Written 2 January 2027. Line `cc/line`, head before the call `5cd61a91`; three commits, not pushed: `0cafd045` (the day below 0), `c6483c3e` (the condition of `PAY-201` and the beginning of a cycle), `040d5969` (`BREAKS.md`). The call was narrowed while it ran to points 1, 2 and 3; points 4 and 5 are a list in `STATE.md` §3. No Rust was written, nothing under `crates/` or `conformance/`, no marker set, no new requirement number.

## 1. Does a condition of `PAY-201` now meet `PAY-213` in the whole draw?

**No, and none stated in what the account keeps can.** The best one is built; it leaves three of 23,300 drawn runs otherwise than a rule would that knew which payments stood.

- **Call 44's candidate** (`credited_day <= opened_on < returned_day`, R1) fails. By hand first (`HAND.md` H1): a claim that a step takes at 11:00 and a payment that a later step of the same day takes back have `opened_on = returned_day`, the candidate calls the payment gone, and the claim stays set aside: 934 cents against the issuer. In the draw 63 runs end otherwise than with the built condition, 34,050 cents together (first seeds 4500642 with 2,562 cents, 4501115). B-152.
- **How the built condition was come to**, each step by a case that failed: H1 asks that the day of the return count (`<=` at the end, R2); H2 (a claim that came after the return on its day, 438 cents) forbids that for a payment an earlier step took back, so the day counts only for the payments *this* step takes back (R3); H10 (a payment credited and taken back by one step, after the claim) forbids that for a payment the step itself credited (R4). R4: a returned payment stood on a dispute if its `credited_day` is not after `opened_on`, and either `opened_on` is before its `returned_day`, or this step takes the payment back and a step before it credited it.
- **Why no condition is exact.** PB26 (a payment credited by a step before the claim's, same day: it stood) and PB30 (credited by a later step of the claim's day: it did not) leave the same `credited_day = opened_on < returned_day`; time stamps do not decide (H4). R4 takes both as having stood. In PB30 that is 482 cents against the cardholder, and it costs only where the claim was taken by a late step, which is the first exception `PAY-213` already names. B-153, open.
- **The draw**: 23,300 runs, seeds 4500000 to 4622499 (none of 4410000 to 4432699), rules versions 15 to 21, 8,200 drawn with a late fee of 3,000, 6,500 of a tighter draw (every record near a due day, four steps a day, late steps); 38,454 claims, a returned payment stood on 12,178. Models A and B end every run with the same tables after every TICK.
  - Against a copy of model A that is told which payments stood (X): the built condition ends with other tables in **3 runs, 410 cents together**: 4527517 (version 19, 306), 4610287 (104), 4611903 (0). Each has a claim that a late step took. The three were not read record by record.
  - Other readings against the built one: W (built before the call) 34 runs, 17,340 cents; R1 63 runs, 34,050; R2 1 run, 2,819; R3 none (no drawn run has H10's form; the hand case alone tells R3 from R4).
  - Against the account without the payments: same 19,885; nothing came back 211; by the days (`PAY-219`) 272; another day (PB19, PB20, the exceptions of `PAY-213`) 46; other late fees 2,865, **not compared**; **wrong 21**. X has the same 21, so none is a matter of which payments stood. Put to kinds (`STATE.md` §3.6): 12 with a fee charged again (my judge's account bears the fee from its first day, `PAY-213` from the return; not compared); 7 are the price of the day below 0 (B-154, point 3 below); 2 are PB20 with the claim's own credit (4528834, 4622358, 118 and 119 cents for the cardholder), which my judge did not put to PB20 because it looks at credits of other disputes only.

## 2. B-149: built

The beginning of a cycle is compared with what the kept book gave before the step, for the running cycle bit 0 of `LEDGER.grace`. Worked by hand first (`HAND.md`, example PB28): 1,734 cents for the cardholder under the reading before, none now. In the draw the built reading ends apart from the other in 13 runs, 11,885 cents together (4501876 with 2,192, 4512316 with 1,525). Of the twelve that `drawsum.py` lists, nine are wrong under the other reading and same under this one, one is wrong there and "by the days" here, two end the same with a table apart on the way, and one is a fee run that is not compared. No run is wrong under the built reading and same under the other (wrong: 21 against 31), and a reading that asks both questions ends every run as the built one. The other reading is in `payments-design.md` §17 with its price.

## 3. B-148: built, and it has a price the ruling's test did not show

Each closed day counts at least 0 where a cycle is formed anew (`PAY-142`, `PAY-144`, both models, the comparison of `PAY-219`). The test of the ruling is met: the six seeds (4411504, 4412027, 4412863, 4413055, 4416618, 4431491) and the hand cases N2 and N1 end as the account without the payments on both models, and no other example changes (122 examples, 2,172 values, 0 differ at `0cafd045`). B-150 is cured with it on its case (N1b).

The draw shows what it costs. 165 of 23,300 runs end higher than on copies without it, 6,444 cents together, 1,059 at most (seed 4511288, a fee run; then 289, 192). **126 of them equalled the account without the payments before and now owe more**; 15 owed less and now owe the same. Seven more are then equal neither to that account nor to the sum `PAY-219` names, because a dispute credited after the return in the same cycle takes its days off as they stand (4610942: 23,040 owed, 23,000 without the payments, 23,050 by `PAY-219`). B-154, open. Smallest case by hand: F144 in `HAND.md`, 75,000 cent-days against 65,000.

## 4. Points 4 and 5: left

`STATE.md` §3: the three fee runs, B-150, B-151, the runs to read record by record, the plants without an example, and what this draw left (§3.6), each with seeds and the script that shows it. A second agent had read the eleven runs before the narrowing; its readings are reported there and **not checked by me**.

## 5. The draw

| draw | version | fee | seeds | runs | same | nothing came back | by the days (`PAY-219`) | another day (PB19, PB20) | other late fees | wrong | ends otherwise than X | what the departing runs are |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ret | 15 | 0 | 4500000 to 4503999 | 4000 | 3933 | 38 | 21 | 8 | 0 | 0 | 0 |  |
| ret | 15 | 3000 | 4510000 to 4513999 | 4000 | 2384 | 34 | 8 | 0 | 1566 | 8 | 0 | 8 wrong: a fee charged again |
| tight | 15 | 0 | 4600000 to 4602999 | 3000 | 2863 | 22 | 96 | 16 | 0 | 3 | 0 | 3 wrong: the floor and a later credit (B-154) |
| tight | 15 | 3000 | 4610000 to 4611999 | 2000 | 1544 | 16 | 58 | 3 | 376 | 3 | 2 | 3 wrong: the floor and a later credit (B-154); 2 end otherwise than X (B-153) |
| ret | 16 | 0 | 4520000 to 4520999 | 1000 | 988 | 7 | 4 | 1 | 0 | 0 | 0 |  |
| ret | 17 | 0 | 4521000 to 4522199 | 1200 | 1183 | 10 | 6 | 1 | 0 | 0 | 0 |  |
| ret | 17 | 3000 | 4523000 to 4523599 | 600 | 332 | 4 | 1 | 0 | 262 | 1 | 0 | 1 wrong: a fee charged again |
| ret | 18 | 0 | 4524000 to 4525199 | 1200 | 1176 | 16 | 7 | 1 | 0 | 0 | 0 |  |
| ret | 18 | 3000 | 4526000 to 4526599 | 600 | 354 | 5 | 2 | 0 | 237 | 2 | 0 | 2 wrong: a fee charged again |
| ret | 19 | 0 | 4527000 to 4527999 | 1000 | 991 | 5 | 2 | 2 | 0 | 0 | 1 | 1 ends otherwise than X (B-153) |
| ret | 20 | 0 | 4528000 to 4529199 | 1200 | 1174 | 17 | 6 | 2 | 0 | 1 | 0 | 1 wrong: PB20 with the claim's own credit |
| ret | 20 | 3000 | 4530000 to 4530599 | 600 | 336 | 5 | 1 | 0 | 257 | 1 | 0 | 1 wrong: a fee charged again |
| ret | 21 | 0 | 4531000 to 4531999 | 1000 | 981 | 10 | 6 | 3 | 0 | 0 | 0 |  |
| ret | 21 | 3000 | 4532000 to 4532399 | 400 | 226 | 5 | 2 | 0 | 167 | 0 | 0 |  |
| tight | 17 | 0 | 4620000 to 4620499 | 500 | 476 | 7 | 13 | 4 | 0 | 0 | 0 |  |
| tight | 18 | 0 | 4621000 to 4621499 | 500 | 470 | 4 | 21 | 4 | 0 | 1 | 0 | 1 wrong: the floor and a later credit (B-154) |
| tight | 20 | 0 | 4622000 to 4622499 | 500 | 474 | 6 | 18 | 1 | 0 | 1 | 0 | 1 wrong: PB20 with the claim's own credit |
| all | 15 to 21 | | | 23,300 | 19,885 | 211 | 272 | 46 | 2,865 | 21 | 3 | |

A and B differ in no run. `out/drawsum.txt`; per seed `out/draw-*.txt`; scripts `draw45.sh`, `d45.py`, `drawsum.py`. The built models themselves were played on five rows (12,400 runs) and equal the draw's copies seed by seed (`cmp45.py`: apart none).

## 6. Breaks

| | status | what | seeds |
|---|---|---|---|
| B-147 | fixed | a claim after the payment had gone was judged again | PB24, PB25; 34 drawn runs |
| B-148 | fixed | a day below 0 took cent-days off the others | 4411504, 4412027, 4412863, 4413055, 4416618, 4431491 |
| B-149 | fixed | the beginning of the running cycle read from the cut statement | 4501876, 4502047, 4502095, 4503406, 4510863, 4511501, 4512316 |
| B-150 | fixed with B-148 | a return after the cut lowered what the cut charged | hand case N1b |
| B-151 | open, untouched | a claim naming the later statement | `STATE.md` §3.2 |
| B-152 | fixed before it was built | call 44's cure leaves a claim set aside | 4410385, 4500642, 4501115 |
| B-153 | open | a payment of the claim's day that a later step credited counts as one that stood | PB30; 4527517, 4610287, 4611903 |
| B-154 | open | the price of B-148 | 4511288, 4502369, 4610942 and six like it |

## 7. Where I chose

1. **The best condition is built, though it is not exact.** The ruling builds a condition that passes everything and otherwise has the text name the best one. R4 passes everything but PB30, which nothing in the kept fields passes. I built it in the text and both models instead of leaving W built. The other reading, W stays in the models and R4 is only named: PB24 (482) and PB25 (438) stay wrong, and 34 of 23,300 runs, 17,340 cents.
2. **The day below 0 is built on the ruling's test**, which is met, although the draw shows 126 runs that then owe more than the account without the payments against 15 that it sets right. The other reading, a named limit: the six seeds stay 8 to 89 cents below the account without the payments, and B-150 stays (`returned_interest` below 0). It is its own commit (`0cafd045`), so it can be taken out alone.
3. **The comparison of `PAY-219` floors `purchases` too** (`joined_payouts.py`), as its text ("each at least 0") says; before it floored `balance` alone. The draw was not played with the comparison unfloored.
4. **Four new examples** (PB27 to PB30), PB24 and PB25 rewritten. Three hand cases (H2, H10, F144) have no example, and the plants that only they would notice are not in `joined_misread.py` (`STATE.md` §3.5).
5. **`PAY-213` is unchanged.** PB30 is under its first exception as it stands (a claim taken by a step that closed the due day before its `opened_on`); the 2 runs with the claim's own credit are under its second.

## 8. For the owner and his specialist

- A second bit in `DISPUTE.marks`, set when the step that takes a claim still has the last due day to close: it cures PB19 and PB30 (B-153) together. `payments-design.md` §19, item 7.
- PB20 (a credit after the claim in its cycle), now also seen with the claim's own credit: 2 of 23,300 runs, about 118 cents each for the cardholder.
- Whether a return may end the favour of `DISP-092` (B-154), and whether a later credit in a cycle that a return formed should floor too. §17 and §19, item 5.
- The fee that is charged again (§19, item 6): 12 drawn runs that no comparison of mine covers.
- B-151 (§19, item 8).
- The second agent's guess that a turned test should judge a claim only when the due day lies before `opened_on`: untested beyond eleven seeds.

## 9. Not verified

- The second agent's readings (`part-b/`).
- The 2,865 runs of the kind "other late fees" are not compared with the account without the payments; their `SET_ASIDE` at the end equals that account's in 2,828 and not in 37, which I did not look at. The 12 runs with a fee charged again are put to their kind by the mark `FEE_AGAIN` and the day the tables part, not by a comparison.
- Of the 7 runs of B-154 one was read day by day; of the 3 of B-153 none; of the 2 with the claim's own credit, why the test of 4622358 does not fail at the return.
- The branch of model A for an account without a dispute is not floored: without a dispute no `purchases(d)` falls below 0. Reasoned, not run.
- The payments-only models and the Rust of the card year are untouched; no Rust test guards any of this.

## 10. Checks

Written by the agent that finished the call. The line has three more commits, not pushed: `62a27151`, `064f6cc5`, `238dcb69`. **They change two things above:** in §6 the five breaks called "fixed" are `mitigated` in `BREAKS.md` (the file's test allows "fixed" only with a guard that is a test of the workspace), and B-155 is new; the page has 127 examples, not 125.

**The lists** (`out/checks/LIST-*`, run on `040d5969`, started 08:36; `acq`, `later`, `world` 11:23; `later` and `acq` ended after the commits, which change no model and no page of theirs). `STATE.md`'s command with `L=` in front of `light.sh` starts nothing: `light.sh` overwrites `L`. Without `L` the line's worktree is the default.

| List | Checks | Not `exit 0` |
|---|---|---|
| short | 43 | none |
| long | 17 | `pay-mis`, known: 53 of 60 misreadings shown by a stream and by an example |
| pay | 9 | none |
| misA, misB | 1 and 1 (159 and 40 plants) | none; the exit code says nothing about a plant, the table below does |
| acq | 14 | `acq-dropped`, known: the same two rows of RQ37 |
| later, world | 1 and 2 | none |

**The plants of this call**, each against all 168 cases and examples (`plants45.py`, `out/plants45.txt`), not only the first that notices:

| Plant | Model A | Model B |
|---|---|---|
| a claim on which no payment stood is judged again | PB21 PB24 PB25 | the same |
| a payment is gone for every claim of the day of its return | PB29 | PB29 |
| a claim is judged again only where the test has another end | PB17 PB28 | the same |
| a day below 0 counts as it stands (up to the due day; where a cycle is formed anew) | PB27 | PB27 |
| only the payments of this step count for a claim | PB22 | PB22 |
| a claim of the day of the payment keeps what it found | PB26 PB30 | the same |
| a claim is judged again at every return | PB14 PB21 PB24 PB25 | not in the list |
| not in the lists: H2, H10, F144 (`STATE.md` §3.5) | nothing | H2, H10: nothing; F144 has no plant of its own there |

**The other plants.** Three of version 16 were noticed by nothing, as `16.md` and `19-READER.md` said before. Two have an example now, worked in `HAND-RO.md` before the play, both models equal to the hand figures at the first play: RO10 ("the new part comes off the standard balance first", `OFFER-124`) and RO11 ("a refund of a posted purchase is one of the offer whatever it names", *Words*). The third, "the minimum stays what was printed" (`OFFER-122`), can have none: the lowered minimum is read by the division alone, which gives the same with and without it (argued in `HAND-RO.md`; 0 of 25,088 small divisions differ). Four plants of model A are noticed by drawn streams and by no example: `LIFE-072`, `LIFE-118` (the network's count), `PAYOUT-138`, `OFFER-125`. No example was written for them.

**Mended.** `62a27151`: the statuses, and Guards that named plants that are not there (B-127, B-135, B-148). `064f6cc5`: PB21 to PB23 gave the reason of `PAY-201` as it was worded before (B-155; no figure moves). `238dcb69`: RO10 and RO11.

**After the last commit:** `joined_rows.py` 127 examples, 2,297 values, 0 differ on A and on B, versions 18 to 21 0 differ (`out/rows-127.txt`); `joined_rows.py raised`: 1,239 values on each model, 0 not noticed (`out/raised-127.txt`); `joined_check.py`, `lines_check.py`, `sections_check.py` exit 0. The other lists were not run again.

RUSTDOC
