# Call 44, Part 2 (corrections of step 19's reader): state

For an agent that continues cold. Part 1 (call 44 itself) is another agent's, in `~/projects/nanocrick-line`; this part never writes there.

- **Clones** under `~/projects/cy-scratch/part2.Mq5V/` (scratch, not pushed): `c` and `c2`, branch `cc/line` in both, made from `76e6a964`, both at `11bcd1bf`. `c2` was made so that a third commit could be written while the check lists ran on `c`.
- **Commits**, each on the one before:
  1. `ed28d56a`: points 5, 6 and 8 (text), B-139 to B-145.
  2. `c96d3c0a`: point 7 (example BQ9, its plant in both models, the decision row about points, B-119).
  3. `11bcd1bf`: `WORLD-109` names W39 (point 8), B-146, the commit named in B-117, B-118, B-120 to B-123.
- **To bring them to the line:** `git -C ~/projects/nanocrick-line fetch ~/projects/cy-scratch/part2.Mq5V/c cc/line` and fast-forward, or cherry-pick the three on top of Part 1. They meet Part 1 in: the count in `joined_rows.py` (115 here), the ends of the lists `A` and `B` of `joined_misread.py` (one plant added to each), the end of the entries of `BREAKS.md` (B-139 to B-146 here), and `versions-together-examples.md` (one row of the table at the top, one sentence under "Banks on the merchants' side", BQ9 at the end of the file).
- **Scripts** in `part2/` beside this page, each `python3 SCRIPT CLONE`, in this order on a tree at `76e6a964`: `fix56.py`, `fix8.py`, `breaks8.py` (commit 1); `fix7.py`, `fix7b.py` (commit 2); `fix9.py` (commit 3). `lost8.py CLONE HEAD [-w|-v]`, `names8.py`, `count19.py`, `chain.py` are point 8. `h14.py JOINED` plays choice 5 under both readings. `HAND2.md` is the hand sheet of BQ9. `checks44p2.sh GROUP` runs the check lists on `c` (groups `short long later world acq misA misB`), one line a check in `~/projects/cy-scratch/part2.Mq5V/out/LIST-GROUP`, output in `out/c-NAME.txt`.
- **Checks:** done. The seven groups ran on `c` at `c96d3c0a` from 03:09 to 04:01 on 2 January; the document checks, `old_lines_v18.py`, `old_lines_v19.py` and `joined_rows.py` ran again on `c2` at `11bcd1bf` (`part2/recheck3.sh`, list in `~/projects/cy-scratch/part2.Mq5V/out3/LIST-docs3`). Not 0: `pay_check.py misreadings` (53 of 60) and `acquirers_check.py dropped` (two rows of RQ37), both as before. After the checks `c` was fast-forwarded to `11bcd1bf`; both clones hold the three commits, trees clean.
- **Report:** `PART2.md` beside this page.

## Left to do

Nothing of Part 2. No process of this part runs. Open for the owner: `WORLD-905` (B-144); for the parent: the sentence about choice 5 in `PART2.md` section 4, and the Rust check of the form of `BREAKS.md` (`proof-evidence`), which this part did not run.
