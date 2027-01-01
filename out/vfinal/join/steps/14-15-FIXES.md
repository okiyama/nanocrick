# Corrections to 11, 14 and 15, after the fresh reading

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. `origin/cc/line` has it since the morning of 1 January. Head before `fdccdfd1` (step 16), head after **`19f04640`**. What is answered here: `14-15-READER.md` and call 40.

Amounts are cents, a *cent-day* is one cent owed for one day. Short ids stand for `NC-GYM-CARD-RULES-…`.

**Read since: `16-18-READER.md` has corrections to this page's commit, none of them made yet.**

## Since then: one more commit, after step 18 (`215c190d`)

**Call 41, carried out.**

| Condition | What the line has |
|---|---|
| The excepted case as a value | `PAY-219`: the sum is the one formed from the closed days, each at least 0. `PAY-213` points to it. Figures of the smallest case in `payments-design.md` §19 item 5 |
| The check judges it | `joined_payouts.py without` compares these runs with an account whose sum is formed that way, and names them. 1 of the first 200 (run 150, 92 cents); 2 of 1,000 (run 560 too, 0 cents at the end) |
| The other way out | In the same item, as an open question for the owner, with your reason |
| The bytes that step 16 had counted on | Said in `16.md` and in `ALLOCATION.md` |

**An error that longer runs found, and that was mine.** With 1,000 runs and not 200, run 544 was wrong at `19f04640`: 55 cents too much. `PAY-201` judged every claim of the cycle again when a payment came back. Where one late step had taken the claim and then closed the due day, the claim had found no interest running, and the line said that it had. Now a claim keeps what it found, unless the return changes whether the cycle began charged or how its test ended.

- **PB14**, the smallest case: 30,000 and 20,000 bought, the second claimed in the step that closes the due day, 1,000 paid later and returned. 1,110,000 cent-days, as without the payment, and not 1,190,000: 80 cents. Worked by hand too.
- Both joined models are corrected, and the old reading is one of the planted ones. PB14 shows it, and nothing else does.
- **What is left:** where the return does change the test, a claim of such a late step is still taken to have found interest running. No slot says in which step a claim came. `payments-design.md` §8.6 names it. I have no case of it in the drawn runs.

**Runs on that commit:** `without`: 1,000 runs at 15, 200 at 21, and 200 with a late fee, 0 wrong; `joined_payouts.py` 200 at 15, 0 wrong (400 at 15 and 200 at 21 with the same change before the last merge); the examples by hand, the page of payments, its vectors, the cases, 200 runs of openings and the two prose scripts: exit 0. `joined_check.py`: no errors.

**Still not judged by this check:** 3 of 1,000 runs in which a take-back or a claim has another answer without the payment, and, in runs with a late fee, those whose fees differ (13 of 200).

## What is not decided, and what to look at first

**1. One case in which the ruling on returned payments does not hold.** The ruling: a disputed account whose payment comes back bears the interest of the same account without that payment. It holds but where a dispute was credited in a cycle with days on which the account would have been in credit. **Ruled since (call 41): this stays, stated as a value and judged; see above.**

- *Why.* `DISP-092` (version 11) takes `amount × days` off the whole sum of the cycle and stops at 0 for the whole sum. A return forms the sum anew from the days, and each day stops at 0 by itself.
- *Smallest case*, played on both joined models at 36.5%, late fees 0: 100,000 bought on 1 January, 60,000 claimed on 5 February, 80,000 paid on the 10th, the 60,000 found wrong on the 20th. The sum is 0 from then on. With 1,000 more paid on the 11th that come back on the 25th it is 329,920 cent-days: **329 cents more than without them.**
- *How often:* 1 of the 200 drawn streams with disputes and returns (seed 150, 92 cents).
- *What I did.* `PAY-213` excepts the case, `payments-design.md` §19 item 5 names it with its price, and the ruling stands everywhere else. **Call 40 says what to do if the rulings cannot be made to hold on the 200 streams: keep `PAY-193` and keep returns away from claims. Read strictly, this one stream is enough for that. I did not take that way, and it is for you to say whether that was right.**
- *The other way out:* from 15 on `DISP-092` reads the days. Then both accounts pay the 329 cents. It changes the text of 11 against the cardholder: of 104 drawn endings 4 differ, by up to 117,110 cent-days. Tried, not taken.

**2. Two refunds that only together return what was disputed, and the earlier one is taken back.** The place of a refund holds one number, by how much it raised `refunded`, and not what it would have raised alone. 200,000 posted, 50,000 of them in dispute, two refunds of 100,000: the second raises `refunded` to 50,000. When the first goes, the dispute still credits 0 where 50,000 would be right, and if it was won before, 100,000 are owed and not 50,000. Against the cardholder (`credit-balance-design.md` §17 item 11).

**3. The lines I wrote, for the reader:** `PAY-195` to `-218`, `PAYOUT-142` to `-150`, `DISP-168` anew. The heavier ones are `PAY-195` to `-205` (what the days keep as missing when a claim or a verdict comes), `-209` with the mark `FEE_AGAIN` (the second fee of a cycle) and `PAYOUT-143`, `-144`, `-150` (what stays of a refund).

**4. Bytes taken**, with a row in `ALLOCATION.md`: REFUND `32..36` `raised`, `36..40` `stays`; PAYMENT `12..16`, `36..40`, `60..64` `sum0`, `sum1`, `sum2` (the sums of three cycles before the return), and bit 2 of the marks, `FEE_AGAIN`. Step 16 had named the same twelve bytes of PAYMENT as free for a return beside an offer. **They are gone.** That piece of work needs another place.

## The findings, one by one

Each was checked before it was changed. None is refused; the figures of finding 1 are measured another way here, the differences are the same.

| Finding | What the line has now | Example |
|---|---|---|
| 1, `DISP-168` | On a day only those refunds count that had come off by that day. Also in `disputes_refunds.py`, the only model of that folder that has refunds | RD17: 10,137,260 cent-days, not 10,737,260; 8,359 given back, not 7,159. The reader's 10,089,000 and 10,689,000 differ by the same 600,000 |
| 2, `PAYOUT-124` | The held money is in the condition of the mark from 15 on | PB1 |
| 3, `PAYOUT-086` | The same for statements in credit in a row | PB13: 200,000 paid on a limit of 50,000, two statements in credit, nothing paid out on 15 February, paid out on 15 March |
| 4 | See 15-1 and 15-2 | PB11 (denied long ago), PB12 (return first, then a claim) |
| 5, `PAYOUT-138` | For the part that `DISP-161` names, `-137` decides | CD11: nothing due. Literally 1,320,000 cent-days |
| 6 | See 14-6 | CD12 |
| 7 | See 14-3 | CD7, CD10 |
| 8, order in §6.1 | That of `PAYOUT-036` | |
| 8, comma in `-092` | Restored | |
| 8, `-089` | VC9 does not speak of an account with an approval by the network that is open; §10 now says so, and that this came with the join | |
| 8, the day of a part and a take-back | Accepted and named in `credit-balance-design.md` §17: 100,000 cent-days, 200 cents, in the cardholder's favour | |
| 9 | Below, for both pages | |
| `parts_prose.py` | Reads the sections of its own version only. Exit 0 | |

## The rulings

| Ruling | How it is carried out |
|---|---|
| **15-2, interest** | 52,000 and not 696,000 cent-days (PB9). A claim, a verdict and a lapse move what HISTORY keeps as missing (`PAY-195` to `-204`), so a return reads days as the account would have had them. An account with a dispute has a counterpart for each line that forms a sum |
| **15-1, late fee** | 2,000 and not 0 (PB10), as a stated exception to one fee a cycle. The fee stands on the payment that came back. A second dispute gives back no more than was charged: 2,500 and 2,000 charged, 4,500 given back, and not 4,500 of 2,500 |
| `PAY-193` | Gone. Both joined models no longer stop. They stop only beside an offer (`OFFER-134`) |
| **14-3** | A take-back judges the dispute again: what was found wrong and is no longer returned by any refund stays of the refund (`PAYOUT-143`, `-144`). Whole: CD7, nothing owed, no minimum, no late fee, and the refused second claim costs nobody anything. In part: CD10, 30,000 of 60,000 |
| **14-6** | `raised` in the REFUND slot (`PAYOUT-142`), and `-140` lowers by it. CD12: 40,000 credited, 200,000 owed |
| **14-7** | `AUTH.standin_sum` counts in the room from 17 on (`PAYOUT-145`). CD13: 20,000 paid out and 10,000 owed, not 30,000 and 20,000. While the block is open, an approval already reported counts twice, as a hold and in the sum: too little is paid out, and the rest goes with the next request |

**Recorded, no change:**

| Question | As joined | The reader's price |
|---|---|---|
| 14-2, a payout on the day a dispute lapses | Disputes first | 30,000 that day, or with the next request. Nobody loses |
| 14-4, refund and take-back far apart in one window | One day is known for both | No interest |
| 14-5, take-back and claim in one window | Take-backs first | The claim sees 60,000; the other order refuses it |
| 14-1, charges that no hold covers | Waits for 23 | 5,000,000 owed on a limit of 100,000, repeatable |

## Which invariants are judged beside the joined models

This holds for the pages of 14 and 15 too, which said more.

| | |
|---|---|
| Judged by `joined_payouts.py` at every TICK | V2, V3, DV4, DV5, VR1, VC2, VC3, VC5 and VC6 (both in the form of their lines, held money and block included), VC8, VC9, VC12, the sums of VY2 |
| Against a run of the same records without the returned payments | balance, sum and grace (`PAY-213`): `joined_payouts.py without` |
| Not judged by any joined run | VI5 (`PAYOUT-141`), and the other VY |
| Left out for a disputed account with a returned payment (`PAY-194`) | V19, V20, V24, V25, VI1, VI2, VI5, VY5, VY7, VY9. One table no longer has what they compare |
| One author | DV4 and DV5 use the kept book of model A. An error in the book is seen only by model B, and model B is by the same author |

## Smaller limits

- A sum kept on a payment stops at 2³² − 1 cent-days.
- A fee that is charged at a return bears interest from that day on, not from the day on which it would have been charged.
- In no stream of the Rust generator do a dispute and a return meet by design: the set `returns` has no disputes. A default world can have both.

## Checks

Python only, at low priority.

| What | Script | Result |
|---|---|---|
| Examples of every page and every later version on both joined models; the 73 examples of `versions-together` and 27 cases by hand | `joined_check.py examples`, `cases`, `later`; `joined_rows.py`; `joined_hand.py` | exit 0 |
| 14 folders' streams on both joined models and their own | `joined_check.py compare` | exit 0 |
| Payouts and take-backs, 200 streams each at 14, 15, 17, 20 and 21: 0 wrong | `joined_payouts.py` | exit 0 |
| The same records without the returned payments, 200 streams at 15: 0 wrong, and 1 left out (item 1) | `joined_payouts.py without` | exit 0 |
| Offers beside refunds, 200 streams each at 16 and 21 | `joined_rate.py runs`, `lane` | exit 0 |
| Folder of 11: examples, 200 streams | `disputes_check.py`, `disputes_refunds.py` | exit 0 |
| Folder of 14: examples, 200 streams, vectors | `credit_check.py` | exit 0 |
| Folder of 15: examples, planted images, 200 streams, vectors | `pay_check.py` | exit 0 |
| Folder of 15: 53 of 60 misreadings are noticed, the same seven are not as at step 16 | `pay_check.py misreadings` | exit 1 |
| Vectors of the joined models | `joined_vectors.py check` | exit 0 |
| The documents: numbers, lines, facts | the `_prose` and `_docs` scripts of ten folders | exit 0 |

**Wrong readings.** 118 were planted in model A, one at a time. 110 are shown by an example or by a stream of `joined_misread.py`. Five more, all of these corrections (`PAYOUT-138`, `PAYOUT-150`, `PAY-199`, `-201`, `-206`), no example shows; the 200 runs of `joined_payouts.py` do, `PAYOUT-150` in one run alone. The three that are shown by nothing are those of step 16. The 15 in model B run with step 18, on its head.

**Not verified.** No Rust. No generator was run. `pay_prose.py` names five numbers of the prose that no check notices when they are raised; it did at step 16 too.

**Clock.** Begun about 01:50 on 1 January 2027. `19f04640` was committed at about 03:34, its last checks ended at 03:49, those of the three slow lists at 04:34.
