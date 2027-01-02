# Working state of the specialist's brief (D-1001)

Kept by the Fable agent that writes `BRIEF-FOR-SPECIALIST.md`. A successor reads this page first.

- Scratch: `~/projects/cy-scratch/brief.I2dd`. In it: `line/` (clone at `7d935085`), `e3.txt` to `e6.txt` (register entries of the owner-first lists), `cb-design.md`, `st-design.md`, `ch-design.md`, `acq-design.md` (the four unjoined design texts, from the `github/cc/*-text` heads), `docs-auth.md` and `docs-standin-cb.md` (two subagents' citations of the rule documents, with line numbers of the text copies; key passages checked by me), `reg-A.md`, `reg-B.md` (two subagents' index of money entries of the register, when they report), `batch1.log` (first model runs).
- Tools beside this page: `entry.py N [N-M ...]` prints register entries; `play_md.py CLONE PAGE.md` plays hand-worked cases on both joined models; `cases/cases-1.md` holds the cases; `batch1.sh` is the queued run (one shared slot).

## Read so far

- `RULES-main-pc.md`, `vfinal/SOURCES.md`, `vfinal/CALLS-IN-MESSAGES.md` (calls 1 to 42), `main-pc/DECISIONS-MAIN-PC.md`, the register's top lists, its closing lists, and in full the entries of the three owner-first lists and of "Look at these first".
- `vfinal/join/STATE.md`, `steps/7-RULING-NEEDED.md`, `16-18-READER.md`, `14-15-READER.md`, `call-42/REPORT.md`.
- On the line at `7d935085`: the sections on house rules, sources, departures and open questions of the designs of stand-in, clearing in parts, interest, refunds, disputes, credit balance, payments, second rate; examples CD7, CD13 to CD15, PB1, PB9, PB10, PB18 to PB20. Of the unjoined texts: chargebacks (most), statement and account changes (house rules, sources).

## Checked against the documents so far

- TPR 2.2.2 (stand-in liability), 2.3, 2.7, 2.8, 2.9, 2.10.1.1, 2.11.1, 2.11.2, 2.13, 2.13.2, 3.15.1, US 3.3.1; Rules 3.3, 6.2.3, 6.3; Switch Rules 5.4.2: passages read by me at the cited lines.
- The three Federal Register notices hold no late-fee amount (subagent's finding; to be checked by grep before it is written).

## How the brief is built

- One file per item in `parts/` (`i-<name>.md`), the head in `parts/00-head.md`, the contradictions in `parts/z0-top.md`, the closing sections in `parts/z1-change.md`, `parts/x-errors.md`, `parts/x-notverified.md`. `python3 assemble.py` writes `BRIEF-FOR-SPECIALIST.md`: it numbers the items in the order of its list `ROWS` (which also holds the rows of the summary table), puts an item's number where a text says `{name}`, and a model result from `results.txt` where it says `{A1}` and the like. Edit the parts, never the brief.
- State at 21:20 on 1 January: all 20 items, the summary, the contradictions and the four closing sections are written and assembled. The brief is complete as a first version.

## Model runs

- Rule changed at 21:00 (coordinator's message; `RULES-main-pc.md`, "The light queue"): Python model runs go through `~/projects/light.sh`. My three runs that waited in `slot.sh` were stopped by me before they began and started again under `light.sh`.
- `batch1.sh` (cases-1, the 98 examples, seed 202080), `batch2.sh` (cases-2) and `batch3.sh` (case H1) have run; logs `batch1.log`, `batch2.log`, `batch3.log` in the scratch folder; results are in `results.txt`.
- What the runs showed: 19 of 20 cases as worked by hand; D2 differs by one day of interest on $13.30, my error; values in A2, P1 and H1 named the wrong PAYOUT place (place 0 is the request's place), no finding. 98 examples, 1,632 values, 0 differ on both models. Seed 202080: 761 cents, confirmed, at a drawn rate of 99.99%.

## A cold reading

At 21:26 a reading agent read the assembled brief without any other page and checked arithmetic, consistency and unexplained words. About 70 figures came out; three needed a word (a refund case with a missing fact, the cutting off of half cents, the floor of $25.00 for the minimum), 16 inconsistencies and some 20 unexplained words were named. All were worked into the parts (`fix1.py`, `fix2.py` in the scratch folder are the record of the changes) and the brief was assembled again.

## State at the end (1 January, about 21:45)

The brief is complete: 20 items with seven parts each, summary table, contradictions, and four closing sections; no placeholder is left. Nothing was committed, and no repository was changed. The report went to the coordinator by hand-back.

What a successor could still do:

- read Regulation Z itself, if its text is put among the documents, and turn every "as the project's text reads it" into a judgement;
- play the cases of versions 19, 22, 23 and 24 on their own models once those texts are joined;
- check the 21 places of `REGISTER-INDEX-A.md` and `REGISTER-INDEX-B.md` (last sections) that I did not check;
- count in a drawn year how often each case occurs (the brief gives generator settings only).
