@@VERDICT@@

# Fresh reading of call 42 on the joined line

Read at commit `7d935085` of `cc/line`, in a clone of my own. The line before the two commits is `215c190d`. Nothing in a repository was changed, nothing committed.

**Words.** A *return* is a payment that the cardholder's bank sends back. A *take-back* is the merchant withdrawing a refund already credited. *Won* means a dispute decided for the cardholder. *Played again* is the new rule: at a take-back the purchase is gone through once more without the refund that goes (`PAYOUT-146`, `-151`, `-152`). A *step* is one settlement run. At a rate of 3,650 (36.5%), 1,000 cent-days are 1 cent.

**How I know** is given each time: *by hand*, *played* (on both joined models, equal tables), *by script*, *read*. Paths are relative to `docs/intent/gym/card-year/` unless they begin with `gym/`. Amounts are cents. `PAY-`, `DISP-`, `PAYOUT-`, `OFFER-`, `OPEN-` stand for `NC-GYM-CARD-RULES-…`. My scripts are in `call-42-reader/`.

| Commit | Verdict | Reason |
|---|---|---|
| `6a00c67e`, the lines of `PROOF` and two tables | **holds** | The lines it names are the right ones, and the two tables are true. One older gap, no cents (finding 11) |
| `7d935085`, call 42 | **holds with corrections** | All nine findings and all rulings are carried out, in the text and in both models, and the two models agree in every run. @@SUM@@ |

## Before step 19 builds on it, and what can wait

| When | What |
|---|---|
| Before a program of version 14 is written | Finding 1 (name it, or give it bytes), finding 2 (one clause), finding 3 (one sentence), findings 5 and 6 (lines that call a right table wrong) |
| Before a program of version 15 is written | @@P15@@ |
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

- **The text says that this cannot be.** Item 11 says the error "needs two disputes, a purchase charged in parts and two steps within one day". Here each record has a step of its own day if one likes. The author's page says the same ("one step a day: 0 of 3,000").
- **Why no check speaks:** the author's draw posts the last part early. @@DENSE@@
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
- **Why no check speaks:** every example numbers its refunds in the order in which they come. The author's `dense.py` too, as far as I read it. With the time in the order, none of the 98 examples and none of my drawn runs changes (plant 11).
- **How I know:** by hand, and played (`takeback.py`, H1; H1b is the same with the numbers in order, and comes out right).
- **Smallest correction:** in `PAYOUT-146`, "by ascending `posted_then`, then by ascending `refund_s` and then by slot id". A copy of model A with it gives the hand values (@@CURE@@). Within one step the engine goes by number (`DISP-042`), so two refunds of one step with their times against their numbers would then be played otherwise than they were credited. With equal `posted_then` only a claim between the two could notice, and a step takes claims after refunds.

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

@@F4@@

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

@@REST@@
