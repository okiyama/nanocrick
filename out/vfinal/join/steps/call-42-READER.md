**`6a00c67e` holds. `7d935085` holds with corrections. Every finding and every ruling of call 42 is in the text and in both models, every example comes out by hand, and the two models agree in every run. But the new rule, *play the purchase again*, lacks two facts, and the text names only part of that. With one step a day, two verdicts before a part that is posted later leave 50,000 against the issuer; the text says that this needs two steps in a day. And two refunds of one day are played in the order of their numbers, not of their times: 100,000 against the issuer, with one dispute, and the time is in the slot. A returned payment can still leave a trace that no named limit describes (438 cents for the cardholder, found by seed 703099). Several lines elsewhere are false since the change, and some of them make a checker call a right table wrong.**

# Fresh reading of call 42 on the joined line

Read at commit `7d935085` of `cc/line`, in a clone of my own. The line before the two commits is `215c190d`. Nothing in a repository was changed, nothing committed.

**Words.** A *return* is a payment that the cardholder's bank sends back. A *take-back* is the merchant withdrawing a refund already credited. *Won* means a dispute decided for the cardholder. *Played again* is the new rule: at a take-back the purchase is gone through once more without the refund that goes (`PAYOUT-146`, `-151`, `-152`). A *step* is one settlement run. At a rate of 3,650 (36.5%), 1,000 cent-days are 1 cent.

**How I know** is given each time: *by hand*, *played* (on both joined models, equal tables), *by script*, *read*. Paths are relative to `docs/intent/gym/card-year/` unless they begin with `gym/`. Amounts are cents. `PAY-`, `DISP-`, `PAYOUT-`, `OFFER-`, `OPEN-` stand for `NC-GYM-CARD-RULES-…`. My scripts are in `call-42-reader/`.

| Commit | Verdict | Reason |
|---|---|---|
| `6a00c67e`, the lines of `PROOF` and two tables | **holds** | The lines it names are the right ones, and the two tables are true. One older gap, no cents (finding 11) |
| `7d935085`, call 42 | **holds with corrections** | All nine findings and all rulings are carried out, in the text and in both models, and the two models agree in every run. Findings 1 to 3: money in the play again. Finding 4: a trace of a returned payment. Findings 5 to 7: lines that the change made false. |

## Before step 19 builds on it, and what can wait

| When | What |
|---|---|
| Before a program of version 14 is written | Finding 1 (name it, or give it bytes), finding 2 (one clause), finding 3 (one sentence), findings 5 and 6 (lines that call a right table wrong) |
| Before a program of version 15 is written | Finding 4 (one condition, or one more named limit) |
| Before step 19 | Nothing of this touches what step 19 changes: it takes byte 2 of REFUND and bytes 40 to 41 of APPROVAL, and the play again reads neither (*read*) |
| Can wait | Findings 7 to 11, and the missing examples (section *Plants*) |

## Findings, by weight

### 1. Two verdicts, and then a part is posted: the play again gives out money that was not there

- **Place:** `rules/credit-balance-specs.md:99` (`PAYOUT-152`); `rules/credit-balance-design.md:593` (§17, item 11).
- **Hurts:** the issuer, 50,000 here.
- **What is wrong:** `PAYOUT-152` asks what the purchase had posted when a dispute ended. It takes the least of what is posted now and of the `posted_then` of refunds that came after. When no refund came after the verdicts, that is what is posted *now*, with every part that was posted since. No slot holds what was posted at a verdict. CD23 works only because a third refund happens to stand behind the verdicts.
- **Smallest case** (CD23 without its third refund): 200,000 posted. Claims of 150,000 and 50,000. A refund of 100,000 on 3 January and one of 200,000 on the 5th. Both claims are won on the 5th and credit 0. 100,000 more are posted on the 6th, and then the second refund is taken back.

| | First claim | Second claim | Stays | Owed |
|---|---|---|---|---|
| By hand, as on the account without that refund | 100,000 | 0 | 100,000 | **100,000** |
| By the text, and both models | 100,000 | min(50,000; 300,000 − 100,000 − 100,000) = 50,000 | 150,000 | **50,000** |

- **The text says that this cannot be.** Item 11 says the error "needs two disputes, a purchase charged in parts and two steps within one day". This case does not. The author's page says the same, and counts 0 wrong of 3,000 with one step a day. Played with one step a day at its end, this case gives the same 50,000 (`daily.py`).
- **Why no check speaks:** in the author's draw, as in mine, a part seldom comes between a refund and its take-back with both verdicts before it. I built the case; no draw of mine hit it.
- **How I know:** by hand, and played (`takeback.py`, H2).
- **Smallest correction:** name the case in item 11, with its price, and take the sentence out that says it needs two steps in a day. The cure is the one that item 11 has for CD20 in another place: four bytes for what was posted at the verdict, and the DISPUTE slot has none free in `32..40`. This is a question for the coordinator (question 1).

### 2. Refunds of one day are played in the order of their slot numbers, not of their times

- **Place:** `rules/credit-balance-specs.md:97` (`PAYOUT-146`: "by ascending `posted_then` and then by slot id").
- **Hurts:** the issuer, 100,000 here; with the numbers the other way round nobody.
- **What is wrong:** the sender chooses the number of a refund. Two refunds of one day with the same `posted_then` are played by number. A claim between them (CD22) is placed by its time. So a claim can come after the refund that is played second and before the one that is played first. `refund_s` is in the slot, and `PAYOUT-151` already reads it.
- **Smallest case**, one dispute, a step after every record: 200,000 posted. On 5 January a refund with number 1 of 100,000 at 02:10; a claim of 100,000 at 05:10; a refund with number 0 of 100,000 at 07:10, which returns all that was claimed; a refund with number 2 of 10,000 at 09:10. Number 2 is taken back on the 6th. 100,000 more are posted on the 7th, and the claim is won.

| | `refunded` after the take-back | Credited | Owed at the end |
|---|---|---|---|
| By hand; also played without the refund that goes | 100,000 | 0 | **100,000** |
| Both models | 0 | 100,000 | **0** |

  The refund that goes had nothing to do with it: its take-back gives the dispute 100,000 that another refund returned.
- **Drawn:** of 2,000 runs of `rlate.py` 13 are wrong, and two of them are this: seed 520824 (one claim between two refunds of 2 January, 100,000) and seed 521030 (10,000). The author's draw may hold some too: he did not read his last 11.
- **Why no check speaks:** every example numbers its refunds in the order in which they come. With the time in the order, none of the 98 examples changes (plant 12).
- **How I know:** by hand, and played (`takeback.py`, H1; H1b is the same with the numbers in order, and comes out right).
- **Smallest correction:** in `PAYOUT-146`, "by ascending `posted_then`, then by ascending `refund_s` and then by slot id". A copy of model A with it gives the right end (tried on the two drawn cases above, seeds 520824 and 521030, which it puts right). Within one step the engine goes by number (`DISP-042`), so two refunds of one step with their times against their numbers would then be played otherwise than they were credited. With equal `posted_then` only a claim between the two could notice, and a step takes claims after refunds.

### 3. A late step that credits a refund and lets a dispute lapse

- **Place:** `rules/credit-balance-design.md:593`; `rules/disputes-specs.md:123` (`DISP-066`).
- **Hurts:** the cardholder, 50,000 here. Item 11 speaks only of the issuer.
- **What is wrong:** item 11 says "a single step credits its refunds before it ends its disputes". It does. But the slots then say the opposite: a refund gets the step's last day, a lapse gets the closed day it lapsed on. So the play again puts the lapse first.
- **Smallest case:** cycle day 15, 200,000 posted. 50,000 claimed on 3 January lapse on 15 March; 150,000 claimed on 1 February stay open. No step runs from 15 to 18 March. Refunds of 100,000 and of 50,000 come on the 15th. The step of the 18th credits both, and then the 50,000 lapse. The 100,000 are taken back. 100,000 more are posted on the 19th, and the 150,000 are won.

| | `refunded` of the open claim | Credited | Owed |
|---|---|---|---|
| By hand; also played without the refund that goes | 0 | 150,000 | **50,000** |
| Both models | 50,000 | 100,000 | **100,000** |

- **How I know:** by hand, and played (`takeback.py`, H3).
- **Smallest correction:** name it in item 11, or order a lapse by the day of its step. A lapse is known by its `state` 5; the day of its step is not in the slot.

### 4. A claim that found interest running is set aside when a later payment comes back

- **Place:** `rules/payments-specs.md:195` (`PAY-201`); `rules/payments-design.md` §8.6 and §19, item 7; PB20.
- **Hurts:** the issuer, 438 cents here.
- **What is wrong:** a return judges again the claims of every cycle whose test it turns, "as the claim would have found it". It judges with the cycle as it is now, with every credit that came since. If the dispute itself has been won in part, that credit can have made the start of the cycle free. Then the claim is set aside, although it found interest running on its day, with the payment or without it. The payment had not even come when the claim was made.
- **Smallest case** I have, at 3,650 (limit 200,000, cycle day 1): 30,000 bought on 1 January; 40,000 paid late, on the 26th; 60,000 bought on the 28th; the 30,000 claimed on 6 February, while interest runs; 100,000 paid on the 25th, a day late; 15,000 found wrong on the 26th; the 100,000 come back on the 27th. By hand 35,000 are owed on all 29 days of the cycle.

| | With the payment that came back | Without it |
|---|---|---|
| `DISPUTE.marks`, bit `SET_ASIDE`, after the return | 1 | 0 |
| Sum of the cycle | 15,000 less on 6 days: **925,000** | 35,000 × 29 = **1,015,000** |
| Owed on 2 March | 35,925 | 36,015 |
| Owed on 2 April | **36,693** | **37,131** |

- **The text does not describe it.** PB20 and item 7 speak of a claim that "found no interest running with the payment", and of another dispute's credit. The exception in `PAY-213` ("a credit given later in the cycle of the claim") can be read to cover it. The check of `joined_payouts.py without` does not take it so: it asks for a credit of *another* dispute, and reports seed 703099 as wrong.
- **How I know:** drawn (seed 703099, version 15, 1 of 6,000 runs), cut down by script (`trace.py`), then by hand and played (`ownclaim.py`).
- **Smallest correction:** in `PAY-201`, judge again only disputes whose `opened_on` is not before the `credited_day` of the earliest payment that the step takes back. An earlier claim cannot have found anything else. In a copy of model A the case then gives 1,015,000 and 37,131, every example and joined case still holds, and 600 runs (700000 to 700299, 703000 to 703299) have none wrong. Seed 703099 itself is then left with a difference of 171 cents that the script puts under `PAY-219`; I did not read it further. PB20 stays as it is. Or name the case in item 7 and in `PAY-213`.

### 5. Two invariants call a right table wrong

- **Place:** `rules/disputes-specs.md:235` (`DISP-131`, DV8), with `:127` (`DISP-069`) and `rules/disputes-design.md:387`, `:438`, `:601`.
- **What is wrong:** DV8 says that no byte from 27 on of an ended dispute changes, but for two credited charges. `PAYOUT-147` now lowers `refunded` (bytes 36 to 39) of ended disputes at a take-back. In CD18 DISPUTE 20 goes from 100,000 to 50,000, in CD23 DISPUTE 22 from 50,000 to 0. No line makes an exception.
- **Place two:** `rules/disputes-specs.md:239` (`DISP-164`, VR1), which `PAYOUT-078` takes over. It wants a `debit` of 0 on a refund that is not credited, and `new_part + debit` at most the `refund_amount`. CD17 ends with REFUND 15 in `state` 2 with a `debit` of 100,000. The piece that `PAYOUT-144` makes of it has an amount of 0 and a `debit` of 100,000. Partly older: every refund with a `debit` that was taken back breaks the first half since version 14.
- **Hurts:** nobody's money. But `PROOF-1511` runs CD1 to CD23 and wants "of the invariant checker no violation". A checker built from these lines fails on right tables.
- **Why no check speaks:** `disputes_invariants.py` compares bytes 27 to 35, 48 to 55 and from 60, and leaves 36 to 47 out. `broken()` in `joined_payouts.py` does not judge either line.
- **How I know:** read, and the values are in the examples.
- **Smallest correction:** a clause in `DISP-069` and `DISP-131` for `refunded` from version 14 on, when a refund of the purchase was taken back between the two barriers; and in `PAYOUT-078` "`debit` of 0 when it is neither credited nor taken back", with the piece of `PAYOUT-144` left out of the second half.

### 6. `PAYOUT-092` still reads `stays` as a number without a sign

- **Place:** `rules/credit-balance-specs.md:207`, "`REFUND.stays` (`u32` at byte 36)". Lines 55, 100 and 195 have `i32`.
- **What is wrong:** read as the line says, the −100,000 of CD17 is 4,294,867,296. The invariant VC12 (nobody is paid out more than came in) then holds for anything.
- **Smallest correction:** `i32`.

### 7. Where the stamp of a refund now matters, and a line says that it does not

- **Place:** `rules/disputes-specs.md:46` (`DISP-148`).
- **What is wrong:** it says that two streams which differ only in the `timestamp_ns` of one record give the same, but for the stored second, unless the record is a claim or a verdict (and two more). Since `PAYOUT-151` compares `claim_s` with `refund_s`, a REFUND record belongs to the exceptions from version 14 on.
- **Case, played** (`stamp.py`): CD22 with the stamp of its first refund changed from 5 January 02:10 to 05:15, its place in the stream kept. The claim of 05:10 is then credited 0 instead of 100,000, and 200,000 are owed instead of 100,000.
- **Smallest correction:** name `REFUND` from `R = 14` on among the exceptions.

### 8. A claim that was cut while a refund stood stays cut

- **Place:** `rules/credit-balance-design.md` §17, item 7. It names a claim that was *refused* because nothing was left. It does not name one that was *cut*.
- **Hurts:** the cardholder, 60,000 here.
- **Case, played** (`cutclaim.py`): 100,000 bought, 60,000 refunded on 5 January, the whole 100,000 claimed two hours later. `disputed` is 40,000. The refund is taken back on the 6th. The claim is won and credits 40,000; 60,000 are owed. Without the refund it credits 100,000 and nothing is owed. A second claim about the same purchase is refused (`state` 9).
- Older than this commit. The author's script puts such runs aside as "not judged", so its count of wrong runs does not hold them.
- **Smallest correction:** a clause in item 7 with this figure.

### 9. A changed `posted_then` is noticed by nobody

- **Place:** `rules/credit-balance-specs.md:174` (`PAYOUT-079`, VR7). It lists the bytes of a credited refund that never change, and leaves out 32 to 35. `PAYOUT-046` says that they never change, and `PAYOUT-148` only bounds them from above.
- **Smallest correction:** add "32 to 35" to the bytes of a refund that was credited at the earlier barrier. *Read.*

### 10. The limits are true, but some have no upper end, and one is dearer than its figure

See section *The limits tried*.

### 11. Small and older

- With `R = 16` and `OFFERS` 0 no line of the operators says what they do. `OPS-335` speaks of `OFFERS` 1 alone; for settlement `TICK-203` says it. Older than `6a00c67e`. *Read.*
- `engine/engine-design.md:1229` calls REFUND 32 to 39 free. That is true of version 9, of which the sentence speaks, and false from 14 on. *Read.*

## The nine findings and the rulings: carried out?

*Text, A, B* say whether I found it there. *By hand* is the smallest case, worked before I looked at the models. Every example named was also played by `joined_rows.py` on both models: 98 examples, 0 values differ.

| What | Text | A | B | Smallest case by hand, and the models |
|---|---|---|---|---|
| Finding 1, a fee charged again counts twice | `PAY-198` | yes | yes | PB10: 2,000 × 23 + 2,000 × 3 = **52,000**. Same |
| Finding 2, a statement cut late | `PAY-197` | yes | yes | PB16: what was due is 106,405; the next cycle bears 106,405 on its 19 days to the due day, 2,021,695, and no interest from a test that was never made. With and without the payment 109,597 are owed on 2 May. Same |
| Finding 3, whether a test failed before and after | `PAY-201` | yes | yes | PB17: 6,593 owed on 2 April with the payment and without it. Same. But see finding 4 |
| Finding 4, the exception | `PAY-219`, `PAY-213` | as a value in the check | not used there | PB18: 10,000 × 6 days = 60,000 cent-days, **60**. Same |
| Finding 5, question 2: two refunds only together | `PAYOUT-142`, `-146`, `-151` | yes | yes | CD14: 50,000 credited again, whichever refund goes. Same |
| Finding 6, question 3: a debit that outlives its refund | `PAYOUT-143`, `-144` | yes | yes | CD16: 50,000 owed. CD17: `stays` −100,000, 0 owed. Same |
| Finding 7, question 4: a limit beside an offer | `second-rate-design.md` §17, item 10 | none needed | none needed | RO9: 11,500,000 less 11,100,000 cent-days = **400**. Same |
| Finding 8, sentences about free bytes | made true | | | *Read.* One more is stale by now (finding 11) |
| Finding 9, the opening day | `DISP-074`, `OPEN-033` | yes | yes | OA7. Same |
| The 7 of 438 | `PAYOUT-146`, `-152` | yes | yes | CD18: 50,000 are left for two claims together, not 100,000. Same. Findings 1 to 3 are what is left |

**The bytes.** `posted_then` (`u32` at 32) and `stays` (`i32` at 36) agree with `ALLOCATION.md`. I searched the texts of versions 19, 22, 23 and 24 on their branches: none claims REFUND 32 to 39. A refund is at most 99,999,999, so `i32` is wide enough.

**The rule documents.** No ruling of call 42 cites one. The network's transaction processing rules of 9 June 2026, section 2.13, let a refund be reversed or lowered within one calendar day, for a clerical error. Every example keeps to that. What a take-back does to a dispute is not said there, so nothing contradicts the rulings. The Regulation Z papers in `~/card-year-docs` are threshold notices; they do not hold the text of 1026.13 or 1026.54, so the interest rulings could not be checked against it there.

## Where the author had to choose

I do not decide. *One thing?* says whether the text can be read in one way only.

| Fork | One thing? | Smallest case where the readings part |
|---|---|---|
| The difference goes on the refund that goes, or into the `debit` of the one that stands | Yes (`PAYOUT-143`, `-046`) | CD16: the same balance. In the other reading the standing refund takes 50,000 more off on the days on which both stood: 50 cents a day at 36.5%, at most two days, since a take-back is due by the next day. *By hand, not played* |
| `stays` is a credit of the dispute, or money of the merchant | Yes (`PAYOUT-144`) | CD19: 0 owed, or 60,000 in credit |
| Refund or verdict first on one day | Yes, refund first (`PAYOUT-146`) | CD20: 50,000 against the issuer as built. With the verdict first in the slots' order, the same amount against the cardholder where the refund did come first |
| A claim of the day of a refund, by time or by day | Yes, by time (`PAYOUT-151`) | CD22: 100,000 credited, or 0. **Refunds among themselves go by number, not by time** (finding 2) |
| A fee charged again on a cut statement | Yes, named | 70 cents in the text's case. See *The limits tried* for more |
| Claims judged by another day | Named, but not all of them | PB19 80 cents, PB20 560 cents, and finding 4 |
| `stays` with a sign | Yes, but for `PAYOUT-092` (finding 6) | CD17: 0 owed, or 100,000 |

## The limits tried

| Limit | What the text says | What I got |
|---|---|---|
| CD20 (§17, item 11) | 50,000 for the cardholder; two steps in one day | True for its case. No upper end: the same case with amounts twenty times as large gives 1,000,000 (*played*, `scale.py`). "Two steps within one day" is not true of its neighbours (findings 1 and 3) |
| RO9 (`second-rate-design.md` §17, item 10) | 400 against the cardholder | True. It grows with the offer; the text says that it is a refund as large as the offer |
| A fee charged again on a cut statement (`payments-design.md` §19, item 6) | 70 cents; "can cost the interest of a whole cycle on everything bought in it" | True, and the sentence is the real price. With 500,000 bought on 2 March the cycle costs **15,588** where the other reading has 0 (*played*, `pbs.py`; by hand 500,000 × 31 = 15,500 cents, the 70 of the text, and 18 on the late fee that my run then has). The table should have this row beside the 70 |
| PB19 (§19, item 7) | 20 cents a day on 20,000 | True. It grows with the amount in dispute |
| PB20 (§19, item 7) | 20 cents a day on 20,000, for the cardholder | True for its case. Not the only way to it (finding 4) |
| `PAY-219` | up to 761 cents in 6,000 runs | Not exceeded: most was 373 (seed 705237) in 6,600 runs of mine. It is a figure of drawn runs, not a bound, and the text says so |

## Fresh runs

| Script | Seeds | Runs | A and B differ | Wrong |
|---|---|---|---|---|
| `joined_payouts.py`, 14 / 15 / 17 / 21 | 720000, 710000, 735000, 730000 | 1,000 / 1,500 / 400 / 700 | 0 | 0 by the invariants |
| `feeab.py`, 15, fee 3,000 | 740000 | 1,000 | 0 | not judged |
| `again.py`, 15 / 21 | 750000, 755000 | 1,000 / 400 | 0 | 0 by the invariants |
| `rdense.py`, mine, 14 | 500000, 501000, 510000, 511000 | 7,200 | 0 | 0 |
| `rlate.py`, mine, 14: the last part is posted late | 520000 | 2,000 by the hour, 2,000 by the day | 0 | **13 and 0**, all for the cardholder, at most 100,000 |
| `joined_payouts.py without`, 15, model A alone | 700000, 702000, 704000 | 6,000 | | **1: seed 703099** (finding 4) |
| the same with a fee of 3,000 | 706000 | 600 | | 0; 34 with other late fees not judged |

17,200 runs in the first five rows, all with equal tables. Of the 13, two are finding 2. The other eleven stay wrong when refunds go by their time. I read two of them (520044, 520058) record by record, and they are CD20. In the 3,600 runs of `joined_payouts.py` something *stays* of a refund three times and a debit outlives its refund never. So that script hardly tests the new bytes; `dense.py` and mine do.

## Plants

Eighteen misreadings of my own, each in a copy of model A. Looked at: the examples of `versions-together-examples.md` and the joined cases; the examples of `credit-balance-examples.md`; 150 drawn runs each at 14 and 15 against model B; 250 runs of `rdense.py` against model B.

| # | Misreading | Line | Noticed by |
|---|---|---|---|
| 1 | Verdicts before refunds on one day | `PAYOUT-146` | CD20; `rdense` 762001 |
| 2 | The last refund alone says what is returned, not the highest | `PAYOUT-151` | **nothing** |
| 3 | A verdict credits what is in dispute, not what was found wrong | `PAYOUT-152` | no example; drawn 760069, `rdense` 762057 |
| 4 | What stays of refunds that went before is forgotten | `PAYOUT-143` | no example; `rdense` 762058 |
| 5 | More can stay than the refund takes off | `PAYOUT-143` | **nothing**; cannot bite, see below |
| 6 | A refund of the day of a verdict returns nothing of the dispute | `PAYOUT-151` | no example; `rdense` 762051 |
| 7 | A verdict counts from refunds of its own day too | `PAYOUT-152` | **nothing** |
| 8 | A verdict does not look at refunds that were taken back | `PAYOUT-152` | **nothing** |
| 9 | `refunded` of an ended dispute keeps what it has credited | `PAYOUT-147` | CD10; drawn 760069, 761055; `rdense` 762001 |
| 10 | The room is judged by all that the refund took off | `PAYOUT-104` | **nothing** |
| 11 | What stays has no part in the new money | `PAYOUT-144` | no example; `rdense` 762175 |
| 12 | Refunds of one day by their time (the better reading, finding 2) | `PAYOUT-146` | **nothing** |
| 13 | Interest that comes with an earlier cycle is not missing | `PAY-208` | no example; drawn 761003 |
| 14 | A claim is judged again only where its own cycle's test turned | `PAY-201` | PB17; drawn 761091 |
| 15 | The fee charged again goes to the payment credited last | `PAY-203` | **nothing** |
| 16 | The running cycle never has its test turned | `PAY-201` | PB19 |
| 17 | The old part is raised by all that is put on | `PAY-191` | **nothing** |
| 18 | The first day of a dispute is the day after the opening | `DISP-074` | OA7 |

The author's list has none for `PAYOUT-104`, and others for `PAYOUT-144`, `PAY-191` and `PAY-203`. What the unnoticed ones cost:

- **Plant 2: 100,000.** 100,000 posted and claimed; a refund of 100,000 returns all of it; 200,000 more are posted; refunds of 10,000 and 10,000, and the last goes. `refunded` is 100,000 by the text and the claim credits 0. By the misreading it is 0 and the claim credits 100,000 (*played*, `maxret.py`). It is the case of CD12 with a third refund. **An example is missing.**
- **Plant 10: 30,000.** Limit 100,000. 60,000 bought and refunded, 30,000 of them won, 60,000 bought elsewhere. The take-back puts on 30,000, and the room is 40,000, so it is accepted and 90,000 are owed. By the misreading it is refused and 60,000 are owed. At a room of exactly 30,000 it is accepted, at 29,999 refused (*played*, `room.py`). **An example is missing.**
- **Plants 7, 8 and 15:** I did not work out a case. 7 and 8 stand in the same sentence of `PAYOUT-152` as finding 1, and 15 needs two payments that come back in one step. CD23 and PB10 with one more row each would do.
- **Plant 5:** in 4,154 take-backs of 3,000 drawn runs neither limit of `PAYOUT-143` was reached once (`clamp.py`). They do no harm; no example can show them.
- **Plant 17:** only where a refund had a part of new money and something stays. Not worked out.

## The check lists, run again at `7d935085`

| Check | The page | I got |
|---|---|---|
| `joined_rows.py` | 98 examples, 0 differ | the same |
| `joined_check.py` examples, compare, cases, raised, beside; kills, lane, hand, least, vectors, openings, rate 16 and 21 | exit 0 | exit 0 |
| `joined_rows.py raised` | exit 0 | exit 0; 871 values raised, all noticed |
| `credit_check.py` examples, vectors, planted, dropped, payer, raised, compare (300 from my seed 770000) | 77 of 77; 123 vectors, 0 differ | the same |
| `disputes`, `payments`, `openings` examples; `*_prose`, `*_docs` lines and facts | exit 0; `pay_prose` does not notice 5 of 277 | the same, 5 of 277 |
| Plants in model B | all noticed | exit 0 |
| Rust: `proof-core`, `proof-errors`, the machine alone | 234 and 74 passed, 2 ignored | **the same**, exit 0 |
| Plants in model A from number 95 on (43 with the ones that touch this change) | all but three noticed | the same three: `OFFER-122`, `OFFER-124`, *Words* |
| `old_lines_v18.py` | faults: 0 | faults: 0 |
| `joined_check.py later`, `joined_world.py`, `credit_check.py misreadings` | exit 0 | **not run to the end**; I stopped the first for time and did not start the others |

The clock log shows no step back during the runs. No check that I ran disagrees with the page.

## Questions

1. **What was posted at a verdict** (findings 1 and 3). Name both beside CD20, or keep four bytes? One field for what was posted when the dispute ended, and the time of its step, would cure findings 1, 3 and CD20 together. The DISPUTE slot has no room in `32..40`; REFUND `40..48` is held free, but the fact belongs to the dispute.
2. **Finding 4:** the condition on `PAY-201`, or one more named limit?
3. Is a claim that was *cut* while a refund stood (finding 8) to be given back at the take-back?

## Not verified

- No payments specialist has seen any of this. The texts of 1026.13 and 1026.54 were not at hand.
- Findings 5, 6 and 9 are read. I built no checker from the lines.
- Model B was not changed for any cure; the cures of findings 2 and 4 were tried on model A alone.
- One author wrote the text and both models, and the two agree on all my wrong cases. Equal tables say nothing about those.
- "Not judged" runs (another answer to a claim or a take-back) are compared between the models only, in my draws too.
- The cents of the first fork are by hand only. Plants 7, 8, 15 and 17 have no worked case.
- Of the page's checks I did not finish `later`, `joined_world.py` and `credit_check.py misreadings`, and left out plants 1 to 94 in model A, `vecold`, `beside` at 14, version 20, and the author's own seeds of `dense.py`, `again.py` and `feeab.py`.
- Nine of the 13 wrong runs of `rlate.py` are judged by sign and size, or by what cures them, not read.

## Scripts (`call-42-reader/`)

`rh.py` (the author's helpers, unchanged), `takeback.py` (findings 1 to 3), `stamp.py` (7), `cutclaim.py` (8), `ownclaim.py` and `trace.py` (4), `rdense.py`, `rlate.py`, `rstamp.py`, `clamp.py` (draws), `scale.py`, `pbs.py` (limits), `cured.py`, `rplants.py`, `rplants_edits.py`, `maxret.py`, `room.py` (plants), `q1.sh` to `q3.sh` (the lists). Each needs `JOINED` set to `gym/card-year/third-model/joined` of a clone.

