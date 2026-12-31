# Notes, accounts opened during the year (version 18), text lane

- Order of work: examples written by hand first (37 sections, F/C/R/P/X), then the models. First run of both models against them:
  1,576 values each, no mismatch on either. No value of the examples file was changed after that run.
- F1/F3/F5 reproduce the fault at R = 7 on the base's own models; F2/F4/F6 are the same records at R = 18.
- Taken: the draft's A3 with B2 (`LEDGER.opening_day`, written by settlement alone; no close on the opening day).
- 0 means "not yet found", not "before the year". That is also why a run cannot change into the version: X2 against X3.
- Misreadings first run on 37 streams: "an ignored TICK finds" showed on none. The streams were changed and all 37 run again
  on 60 streams: 37 of 37. Silent for every invariant: four, in design section 11.
- Planted at R = 7 on the base's model: skip the second close of an account and all later ones. 48 streams, 36 with another last
  table, 2,843 barriers, no violation. VO2 rejects such a table at R = 18.
- Mutation kinds of the world tried on the set `openings`: 69 on all 38 targets, 70 to 72 on 12 targets each.
- Every run shared the machine with many others (load 35 to 70 on 12 cores), so wall times say nothing.
- Checks and what was not verified: `FOR-INSPECTOR.md`.
- Fix round after the inspection: C16, C17, R10, R11 added; OPEN-015 reworded; five more silent misreadings; figures by
  `openings_check.py price`. Details in `FOR-INSPECTOR.md`, "Fix round".
- Second round, head `a2570ddc`: price figure corrected (150 of 154 owed); the rule is now the day of the message held in its window; AUTH `46..48` is
  granted. Details in `FOR-INSPECTOR.md`, "Second round".
- Leftovers, head `10ed4274`: `OPEN-020` in one reading; costs of the held day in fork 1 (`openings_check.py costs`); the third cost is 3 of 145, not 9.
