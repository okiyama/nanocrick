# Working state of the check against Regulation Z

Kept by the agent that wrote `REG-Z-CHECK.md`. A successor reads this page first.

## Where things are

- The regulation's text: `~/card-year-docs/regz/` (outside every repository). `SOURCE.md` there says from where, which date, and the SHA-256 of each file. `txt/sec-1026.N.txt` is each section as plain text, `txt/supp-I-1026.N.txt` the official comments on it. Edition: eCFR issue of 2026-12-30.
- Scratch: `~/projects/cy-scratch/regz.9MUe`. In it: `line/` (clone at `7d935085`, with the four unjoined heads fetched as `github/cc/*-text`), `branches/` (the citing files of the four branches), `cites-*.txt` (every line that cites the regulation), `check-A.md` and `check-B.md` (two reading agents' tables of 80 and 84 citations, each with the regulation's words beside the project's), `before/` (the brief, its parts and `assemble.py` as they were), `tools/split.py` (made `txt/`), `tools/cm.py FILE HEADING-REGEX [PARAGRAPH-REGEX]` (prints a comment of Supplement I), `tools/fixz.py` with `tools/fixz_data.py` (every change to the brief's parts, as data).
- The brief is built from `parts/*.md` by `assemble.py`. The column "My judgement" of its summary table is in `assemble.py` itself (the list `ROWS`).

## Done

1. Text fetched and split; `SOURCE.md` written.
2. The brief's 72 claims about the regulation judged at the text; the citations of the built versions checked by me; the other texts by the two reading agents, whose findings I read again at the regulation.
3. `REG-Z-CHECK.md` written: changes to the brief, the claims, the findings, ten unlisted gaps, what is not verified.
4. The changes to the brief: `light.sh python3 tools/fixz.py PARTS` (run once; a second run stops, because the old text is gone), then ten rows of `ROWS` in `assemble.py`, then `light.sh python3 assemble.py`, then `light.sh python3 NOTES/tools-main-pc/copyscan.py NOTES/out/main-pc/rulings`. See the last section for how far this got.

## Left for a successor

- The points of section 6 of `REG-Z-CHECK.md` ("Not verified"), above all: the court order on the late fee; whether a payment that waits for a missing time signal bears interest from version 8 on; whether taking back a dispute's credit can cost the cardholder a fee; Appendix M1.
- Gaps 2 to 10 of section 5 were not replayed on the models.
- Nothing was committed. No repository was changed.

## How far the changes to the brief got

All of it, on 1 January 2027 by 22:15 local time.

- `fixz.py` applied 24 whole lines and 19 pieces in 18 part files; ten rows of `ROWS` in `assemble.py` were changed; `assemble.py` reported "items 20 pending 0".
- The copy scan reports four runs (two in the brief, the same two in `parts/i-dispute.md`, line 18, on Rules 6.3). The same four are in the copy kept in `before/`, so none came in with my changes. That line is not mine to change; it is reported in `REG-Z-CHECK.md`, section 4.3, point 10.
- `REG-Z-CHECK.md` is complete as far as it says; its section 6 lists what is not verified.
- Nothing is committed. The changed files in NOTES are: `BRIEF-FOR-SPECIALIST.md`, `assemble.py`, 18 files in `parts/`, and the two new pages `REG-Z-CHECK.md` and `REG-Z-STATE.md`.
