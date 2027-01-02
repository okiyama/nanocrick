# Working state of the check against Regulation Z

Kept by the agent that writes `REG-Z-CHECK.md`. A successor reads this page first.

## Where things are

- The regulation's text: `~/card-year-docs/regz/` (outside every repository). `SOURCE.md` there says from where, which date, and the SHA-256 of each file. `txt/sec-1026.N.txt` is each section as plain text, `txt/supp-I-1026.N.txt` the official comments on it. Edition: eCFR issue of 2026-12-30.
- Scratch: `~/projects/cy-scratch/regz.9MUe`. In it: `line/` (clone at `7d935085`, with the four unjoined heads fetched as `github/cc/*-text`), `branches/` (the citing files of the four branches), `cites-*.txt` (every line that cites the regulation), `tools/split.py` (made `txt/`), `tools/cm.py FILE HEADING-REGEX [PARAGRAPH-REGEX]` (prints a comment of Supplement I), `check-A.md` and `check-B.md` (two reading agents' tables, see below).
- The brief is built from `parts/*.md` by `assemble.py`; I edit the parts only.

## Done

1. Text fetched and split. § 1026.52(b)(1)(ii) in this edition prints $8, and $32 with $43; the section as of 2024-03-01 ($30, $41) is saved beside it. The Federal Register's list of documents on Part 1026 since 2024 is saved: none after 15 March 2024 is a rule on penalty fees.
2. Read by me in the regulation: §§ 1026.5, .10, .11, .13, .52, .53, .54 whole; .12(b), (c), (e); .7(b)(1) to (3), (6), (9) to (11), (13); .2(a)(4), (a)(6); .8(a)(1)(ii); .51(a)(1); .56(b); .9(c)(2)(vi). Comments read whole: 10, 11, 54. Comments read in part: 2(a)(4)-3; 7(b)(2)-1, 7(b)(3)-3, 7(b)(11)-1, -2, -4, -6; 12(b)-1 to -4, 12(b)(3)-1 to -3; 13(b), 13(b)(1), 13(c)(2)-1, -2, 13(d)(1)-1 to -5, 13(d)(2), 13(e), 13(g)(1) to (3); 14(a)-1 to -6; 52(b)(1)(ii)-1, -2.i.J; 52(b)(2)(i)-1 to -3; 52(b)(2)(ii)-1.i, .ii, .vii; 53-1, 53-2; 55(b)(3)-4.iii; 56(b)(2)-1, -2.
3. The citations of the built versions (rules-design, card-year-design, gaps page, approval-life, mid-year-rule) checked by me against the text.

## Running

- Two reading agents check the citations of the other texts against `txt/`: A (interest, refunds, credit balance, payments, second rate: versions 8, 9, 14, 15, 16) writes `check-A.md`; B (disputes, openings, and the four branch texts: statement, chargebacks, account changes, acquirers) writes `check-B.md`. Every "wrong" or "different" row they return is read by me at the text before it goes on the page.

## Still to do

- The page `REG-Z-CHECK.md`; the edits of `parts/*.md`; assemble; copyscan.
