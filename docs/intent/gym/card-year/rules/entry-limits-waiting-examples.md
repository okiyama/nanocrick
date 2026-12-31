# entry limits — Worked Examples That Wait for a Model of Reversals, Parts and Limits Together

Rules: `entry-limits-design.md` §5, `approval-parts-design.md`. These examples stand on reversal and clearing in parts (rules version 7) and on what version 20 gives back. Each is to be played on models that have both, and then becomes an example of `entry-limits-examples.md`. They are cases of the suite `oracle` (`NC-GYM-CARD-PROOF-2439`), and version 20 is not built before they run there; their streams wait for such a model.

They need no new rule. A part and a reversal change the use of an approval, and `ENTRY-029` moves the amount left by the opposite of that change, as one sum for each approval and step. What version 7 says of the hold is taken as it stands: the step confirms with the whole amount, posts what is not posted, lowers the hold to the rest, and ends what has no rest.

A small program (`gym/card-year/third-model/entry-limits/entry_waiting.py`) with version 7's five rules for one approval plays each table and gives every value. It is one program and not two, and it is not the model of either version.

**Common to all examples.** One account with credit enough and one virtual card with a limit of 10,000, reusable unless an example says otherwise. Holds end after 7 days. Steps are hourly; a row "step" is the first one after the row before it, or that of the time named. "Approved" stands for both legs, online with the virtual card. "Part" gives number, amount, and "more" or "final". "Reversal" gives the total reversed. *Left* is `card_left` after the row. States are 1 open, 2 cleared, 4 expired, 5 reversed; hold and posted are those of the approval that the row or the record before it names.

## W01. A purchase is reversed

Nothing is left of the use, so all 80 come back in the step.

| When | What | Left | State | Hold | Posted |
|---|---|---|---|---|---|
| 1 Jan 09:30 | approved 0: 8,000 | 2,000 |  |  |  |
| 1 Jan 10:00 | step | 2,000 | 1 | 8,000 | 0 |
| 2 Jan 09:30 | reversal 0: 8,000 | 2,000 |  |  |  |
| 2 Jan 10:00 | step | 10,000 | 5 | 0 | 0 |

## W02. A part of it is reversed, the rest is charged

30 come back with the reversal. The charge for the other 50 changes a hold into a posting, and the use stays 50.

| When | What | Left | State | Hold | Posted |
|---|---|---|---|---|---|
| 1 Jan 09:30 | approved 0: 8,000 | 2,000 |  |  |  |
| 1 Jan 10:00 | step | 2,000 | 1 | 8,000 | 0 |
| 2 Jan 09:30 | reversal 0: 3,000 | 2,000 |  |  |  |
| 2 Jan 10:00 | step | 5,000 | 1 | 5,000 | 0 |
| 3 Jan 09:30 | part 0: 0, 5,000, final | 5,000 |  |  |  |
| 3 Jan 10:00 | step | 5,000 | 2 | 0 | 5,000 |

## W03. Reversed before it is confirmed

One step confirms the whole amount and releases it. The confirmation moves nothing, the release gives 80 back. The reversal does not prevent the mark when it comes before the record leg: `posted` stays 0.

| When | What | Left | State | Hold | Posted |
|---|---|---|---|---|---|
| 1 Jan 09:30 | approved 0: 8,000 | 2,000 |  |  |  |
| 1 Jan 09:40 | reversal 0: 8,000 | 2,000 |  |  |  |
| 1 Jan 10:00 | step | 10,000 | 5 | 0 | 0 |

## W04. Two parts, together less than the approval

After the first part 30 are posted and 50 held: the use is still 80. The final part ends the hold, and the 10 that nobody claimed come back.

| When | What | Left | State | Hold | Posted |
|---|---|---|---|---|---|
| 1 Jan 09:30 | approved 0: 8,000 | 2,000 |  |  |  |
| 1 Jan 10:00 | step | 2,000 | 1 | 8,000 | 0 |
| 2 Jan 09:30 | part 0: 0, 3,000, more | 2,000 |  |  |  |
| 2 Jan 10:00 | step | 2,000 | 1 | 5,000 | 3,000 |
| 3 Jan 09:30 | part 0: 1, 4,000, final | 2,000 |  |  |  |
| 3 Jan 10:00 | step | 3,000 | 2 | 0 | 7,000 |

## W05. Three parts and a reversal in one step

The approval stands at 8,000 − 2,500 = 5,500. Of that 1,000 + 2,000 + 1,500 = 4,500 are posted and 1,000 stay held. The use falls from 8,000 to 5,500, and 2,500 come back as one sum.

| When | What | Left | State | Hold | Posted |
|---|---|---|---|---|---|
| 1 Jan 09:30 | approved 0: 8,000 | 2,000 |  |  |  |
| 1 Jan 10:00 | step | 2,000 | 1 | 8,000 | 0 |
| 2 Jan 09:10 | part 0: 0, 1,000, more | 2,000 |  |  |  |
| 2 Jan 09:20 | part 0: 1, 2,000, more | 2,000 |  |  |  |
| 2 Jan 09:30 | reversal 0: 2,500 | 2,000 |  |  |  |
| 2 Jan 09:40 | part 0: 2, 1,500, more | 2,000 |  |  |  |
| 2 Jan 10:00 | step | 4,500 | 1 | 1,000 | 4,500 |

## W06. A part, the end of the hold, a late part

The end of the hold gives back the 50 that are still held. The late part takes them again.

| When | What | Left | State | Hold | Posted |
|---|---|---|---|---|---|
| 1 Jan 09:30 | approved 0: 8,000 | 2,000 |  |  |  |
| 1 Jan 10:00 | step | 2,000 | 1 | 8,000 | 0 |
| 2 Jan 09:30 | part 0: 0, 3,000, more | 2,000 |  |  |  |
| 2 Jan 10:00 | step | 2,000 | 1 | 5,000 | 3,000 |
| 9 Jan 00:00 | step | 7,000 | 4 | 0 | 3,000 |
| 9 Jan 09:30 | part 0: 1, 5,000, final | 7,000 |  |  |  |
| 9 Jan 10:00 | step | 2,000 | 4 | 0 | 8,000 |

## W07. Approved, reversed, approved again

A merchant reverses each approval and charges all of them afterwards. He need not wait for a hold to end: every hour gives him the whole limit anew. A charge after a reversal is posted in full. Three rounds bring 300 dollars from a card limited to 100.

| When | What | Left | State | Hold | Posted |
|---|---|---|---|---|---|
| 1 Jan 09:10 | approved 0: 10,000 | 0 |  |  |  |
| 1 Jan 09:20 | reversal 0: 10,000 | 0 |  |  |  |
| 1 Jan 10:00 | step | 10,000 | 5 | 0 | 0 |
| 1 Jan 10:10 | approved 1: 10,000 | 0 |  |  |  |
| 1 Jan 10:20 | reversal 1: 10,000 | 0 |  |  |  |
| 1 Jan 11:00 | step | 10,000 | 5 | 0 | 0 |
| 1 Jan 11:10 | approved 2: 10,000 | 0 |  |  |  |
| 1 Jan 11:20 | reversal 2: 10,000 | 0 |  |  |  |
| 1 Jan 12:00 | step | 10,000 | 5 | 0 | 0 |
| 1 Jan 12:10 | part 0: 0, 10,000, final | 10,000 |  |  |  |
| 1 Jan 12:20 | part 1: 0, 10,000, final | 10,000 |  |  |  |
| 1 Jan 12:30 | part 2: 0, 10,000, final | 10,000 |  |  |  |
| 1 Jan 13:00 | step | −20,000 | 5 | 0 | 10,000 |

## W08. A reversal of more than was approved

The approval stands at 0 and not below. No more comes back than was taken.

| When | What | Left | State | Hold | Posted |
|---|---|---|---|---|---|
| 1 Jan 09:30 | approved 0: 8,000 | 2,000 |  |  |  |
| 1 Jan 10:00 | step | 2,000 | 1 | 8,000 | 0 |
| 2 Jan 09:30 | reversal 0: 12,000 | 2,000 |  |  |  |
| 2 Jan 10:00 | step | 10,000 | 5 | 0 | 0 |

## W09. A reversal after the charge

Nothing is held any more, and a reversal does not lower what is posted. The card gets nothing back. The account still owes the 80.

| When | What | Left | State | Hold | Posted |
|---|---|---|---|---|---|
| 1 Jan 09:30 | approved 0: 8,000 | 2,000 |  |  |  |
| 1 Jan 10:00 | step | 2,000 | 1 | 8,000 | 0 |
| 2 Jan 09:30 | part 0: 0, 8,000, final | 2,000 |  |  |  |
| 2 Jan 10:00 | step | 2,000 | 2 | 0 | 8,000 |
| 3 Jan 09:30 | reversal 0: 8,000 | 2,000 |  |  |  |
| 3 Jan 10:00 | step | 2,000 | 2 | 0 | 8,000 |

## W10. A single-use card

The amount comes back and the card stays ended: the next request gets 9.

| When | What | Left | State | Hold | Posted |
|---|---|---|---|---|---|
| 1 Jan 09:30 | approved 0, single use: 8,000 | 2,000 |  |  |  |
| 1 Jan 10:00 | step | 2,000 | 1 | 8,000 | 0 |
| 2 Jan 09:30 | reversal 0: 8,000 | 2,000 |  |  |  |
| 2 Jan 10:00 | step | 10,000 | 5 | 0 | 0 |
| 2 Jan 10:30 | declined with 9: 100 | 10,000 |  |  |  |

## W11. Legs that contradict each other, reversed

The decision was made for the card itself. The virtual card gets 50 that it never gave, as in E27.

| When | What | Left | State | Hold | Posted |
|---|---|---|---|---|---|
| 1 Jan 09:30 | approved 0, by the card itself with a record leg by the virtual card: 5,000 | 10,000 |  |  |  |
| 1 Jan 10:00 | step | 10,000 | 1 | 5,000 | 0 |
| 2 Jan 09:30 | reversal 0: 5,000 | 10,000 |  |  |  |
| 2 Jan 10:00 | step | 15,000 | 5 | 0 | 0 |

## What the two leave open

- **How often W07 can be repeated.** The credit limit bounds each approval, and what is charged counts against it. A claimed purchase also uses points: with 100 points a merchant gets at most 100 rounds of 99.99 dollars in a cycle, 9,999 dollars, or 50 rounds of 100.00. A purchase with a confirmed online authentication uses none, and then only the number of steps and of request numbers bounds the rounds. The figure of `entry-limits-design.md` §5.3 holds without reversals.
- **Rule 3 and the state 5.** Only an approval that was open is reversed, and its answer is on it already. So a window close never meets a marked approval in state 5 whose answer it still has to write, and `ENTRY-031` needs no change.
- **The mark and the parts.** Bit 1 of `legs` says in version 7 that a part was taken. The mark does not look at it but at `posted`, the sum of the parts that a step has posted: one of them before the record leg prevents the mark, as the one charge does here.
- **A reversal alone in front of the record leg** leaves `posted` at 0. The mark is set (W03).
