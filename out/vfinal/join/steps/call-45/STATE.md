# Call 45: state

For an agent that continues cold. Worktree `~/projects/nanocrick-line`, branch `cc/line`, never pushed; head `5cd61a91` when this call began (2 January 2027, 06:08). Scratch `~/projects/cy-scratch/call45.Tv4Z` (`out/` has every run's output). This folder has the scripts, the hand sheet (`HAND.md`) and, at the end, `REPORT.md`.

## The task

Item 45 of `out/vfinal/CALLS-IN-MESSAGES.md`: `PAY-213` decides; a condition of `PAY-201` is built only when the draw shows it. Six points (the brief): 1 `PAY-201`, 2 B-149, 3 B-148, 4 the three fee runs and B-150, B-151, 5 what call 44 owed, 6 what stays.

## Tools (this folder; `JOINED=~/projects/nanocrick-line/gym/card-year/third-model/joined`, every run through `~/projects/light.sh`)

- `m45.py`: copies of both joined models with a reading each, made in memory from the models' text (nothing in the tree changes): the condition `W`, `N`, `R1`, `R2`, `R3`, and `X` (model A only: the copy is told which payments stood when a claim was taken; it is the measure of a condition, not a rule); `G` (B-149) and `F` (B-148) beside them; the judge against the account without the payments; the draw of call 44 (`draw`) and a second one with several steps a day (`tight`).
- `d45.py runs|show|small`: the draw, one seed, a seed cut down. `par45.sh NAME DRAW FIRST N R FEE PIECES COPY...` runs it in pieces.

## Log

- 06:08 read the pages; 06:50 tools written.
- **First finding (07:00):** the candidate R1 of call 44's report (credited and not yet returned on the claim's day, `credited_day <= opened_on < returned_day`) fails on a seed of call 44's own range: 4410385. A claim is taken by a step at noon while two payments stand; the midnight step takes one of them back with `returned_day` equal to the claim's day. R1 takes the payment for gone on that day and leaves `SET_ASIDE`; the account without the payment has it clear. The balance is equal there (0 cents), the mark is not.

## Left to do

Everything but the tools: see the list in the brief. This page is rewritten as the work goes on.
