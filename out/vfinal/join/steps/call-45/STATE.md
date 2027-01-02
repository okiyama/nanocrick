# Call 45: state

Written 2 January 2027, 07:00; rewritten as the work goes on. The long form at the end is `REPORT.md`.

## Where

- Line: `~/projects/nanocrick-line`, branch `cc/line`, head `5cd61a91`, tree clean. Nothing built yet.
- Build clone (to be fast-forwarded into the line): `~/projects/cy-scratch/call45.Tv4Z/build`.
- Frozen copy of `5cd61a91` for the readings: `~/projects/cy-scratch/call45.Tv4Z/frozen`.
- Scratch outputs: `~/projects/cy-scratch/call45.Tv4Z/out` (copied here into `out/` before the scratch is removed).

## Tools in this folder

`m45.py` (copies of both models by text replacement: readings W, N, R1, R2, R3, R4 on both, the oracle X on A; G, GO, F), `d45.py` (runs, show), `par45.sh`, `draw45.sh` (the draw, 17 rows), `hc45.py` + `hand45.py` (hand cases), `read45.py` (one run step by step), `HAND.md` (sheets, written before the plays).

## Found so far

1. **R1, the candidate of call 44's report, fails.** Hand case H1 (a payment that a later step of the claim's own day takes back): 934 cents against the issuer, both models. Drawn: seed 4410385 of call 44's own range (marks only), seed 4500642 (2,562 cents), and 11 of 1,600 runs of the tight draw.
2. **R2 fails** (H2: a payment that an earlier step of the claim's day took back: 438 cents), **W fails** there too and on PB24.
3. **R3** (R1, and a payment that this step takes back counts with `credited_day <= opened_on`) equals the oracle in 3,200 runs, and fails on hand case H10 (a payment credited and taken back by one step on the day of a claim that a late step took: 482 cents against the cardholder).
4. **R4** (R3, but of this step's payments only those that an earlier step credited) passes H1 to H10 except H3.
5. **H3 cannot be told from PB26 by what the account keeps**: `credited_day = opened_on < returned_day` in both; in PB26 the payment stood when the claim was taken, in H3 it did not (credited by a later step of the claim's day, after a late step took the claim). 482 cents against the cardholder under every condition by days.
6. G (B-149) cures PB27 (case G) on both models; F (B-148) cures N2 and N1 on both models.
7. Fee seeds 4418553 and 4418746: the difference is the fee charged again (`PAY-209`), owed from the day of the return (`PAY-198`, `PAY-213`); being verified by a second agent (part B: points 4 and 5 readings, pages in `part-b/`).

## Running

- `draw45.sh draw` (started 06:40; 23,300 runs, 8,200 with a fee; copies R4.G.F, X.G.F, R1.G.F, R2.G.F, R3.G.F, W.G.F, R4, R4.G, R4.F, R4.GO.F); log `out/draw.log`.
- A second agent reads eleven runs (points 4 and 5).

## Left

Build (both models independently, text, examples, plants, BREAKS), examples on the copies, checks, copyscan, the Rust doc tests once, REPORT.
