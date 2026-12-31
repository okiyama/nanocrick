# Notes, text of rules version 24 (account changes)

Base `cc/v7-text` 8836746e, branch `cc/changes-text`. Regulation text: eCFR issue 2026-12-22, read as XML turned into text.

## What reading the sources gave

- 1026.9(c)(2)(v), comment 9(c)(2)(v)-1.i, 1026.9(c)(2)(vi): as the draft says. A change of the credit limit needs no change-in-terms notice; 45 days only before an over-the-limit fee or penalty rate charged solely for exceeding the lower limit.
- 1026.56(a), (b)(2), (j)(4), comments 56(b)-1, 56(b)(2)-1: as the draft says. Paying above the limit without consent is allowed when no fee is charged.
- NOT in the draft or the rulings: comment 52(a)(1)-3.ii. A limit lowered in the first year after opening: fees above 25% of the lower limit are waived or credited by the end of the next cycle. Late fees are exempt (52(a)(2)(i)) and are the only fee here, so nothing follows. A later version with another fee would have to look at it.
- NOT in the draft: comment 11(a)-2. The refund of a credit balance is measured at the time the refund is due, later purchases may be taken into account. Bears on question 9.
- 1026.55(b)(2), (b)(4): "may", never "must"; rises lawful in the first year. As ruled. (b)(7) (index replaced) exists too.
- 1026.51(a), Regulation B 1002.2(c), 1002.9(a): as the draft says.
- Network manuals: one decline value for funds and credit limit together, nothing on changing the terms of an open account.

## Readings taken

- The gap bound (2 empty places) is fixed by the version, since one run setting is allotted and it goes to Q.
- Facet CHANGE, invariants VG1 to VG7, house rules HR-G1 on.
- Examples worked by hand first (commit "61 worked examples", before any model). Model A gave all 1,953 values at the first run. Model B failed twice through its own code: a method name that hid version 5's, and version 5's test `count == limit`, which is only enough while no limit can be lowered. The second is a trap for the builders: the test has to be `count < limit`.
- The set `changes` of the generator: with the first values (24 accounts, six steps a day, eight changes) the floors "cut in credit with holds", "request limit below the count", "a removal decides" and "overtaken" were 0. `changes_world.py` measures them; with one step a day, 32 accounts, twelve places and payers that overpay all eight are above 0.
- `misreadings` was slow because the reference model was played again for each misreading; its trace is now kept.
- Two misreadings passed all 62 examples (N21 and N22 catch them now), and a third, the rest of the payload not read, needed a row in R14. The page for the inspector is FOR-INSPECTOR.md; head `e416ff03`.

## Fix round

- `changes_values.py` (in the repository) tries the stated values on model A; `payout_fork.py`, `old_lines_v24.py` and `replay_plants.py` (here) made the figures of the page.
- "Refuse while over the limit" does not close the smallest payout case: the account is exactly at its limit before the payout.
- Examples that rest on the term of an approval (`LIFE-117`): L5, L17, R1, R13, found by moving the start of the term in model A.
- eCFR 1026.9(g)(4) is the sister of (c)(2)(vi) for a penalty rate on credit beyond a lowered limit.

## Second round

- Reading 4 of the payout fork is in the text: bytes 60 to 61 of the CHANGE slot, `CHANGE-068` to `-072`, design §12.1. Figures, the lines for the join and what was found are in FOR-INSPECTOR.md, *Second round*.
- "The greatest over the cuts, each by itself" fails with two cuts (L27). Found by working the example by hand.
- An early form of the misreading "the requests of the window of a change count as new" changed nothing, because its number was taken after the step's records. It reads `window_base` now and shows.
- `payout_fork.py` prices six readings on three sets of streams; `replay_plants.py` plants 33 errors.
