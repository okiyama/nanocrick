# Lane E6: state

**W6: build on `454f5b86`** (branch `cc/v6-pipe`), confirmed green in the runs at `453f562b`: kind 7, codes 6 and 7, `answer_ms`, the
AUTH slot, the four parameters with ranges and order of refusal, 99 for an unknown version in tests. The four places of
`LINES-BY-LANE.md` section 9 that were silent at 6 are all changed; the arm `DECLINED` in settlement does not take code 6.

Branch `cc/v6-pipe` in `~/projects/nanocrick-v6-pipe`. Start head `a3964d8f`.

- Whole leg at `453f562b` with the machine alone (`target/e6/leg.log`): 3,973 passed, 1 failed, 20 ignored; no test name of
  before is missing. The failure: four fragments of `mutants/mutants.txt` were gone from my sources. `9ed09f5d` puts them back;
  not yet run. The leg has to be run again at the last head.
- Digests of versions 1 to 5 at `02e5037d`: ALL-SAME. To be run again at the last head (`9ed09f5d` moved lines in settlement).
- New lines: `plants.py`. 47 of 50 plants turned a fitting test red. Three were red for a wrong reason or by an old test
  (OPS-098, OPS-099, SETTLE-092) and are replaced; the replacements wait in the slot queue (`cy-scratch/e6.V0PS/plants4`).
- Older lines at version 6: every operator call, chain and TICK of the old tests is held at 6 too (`a858d792`, not yet run:
  `target/e6/six.log`); `plants6.py` holds the defects that act at 6 alone; `target/e6/drive.sh` feeds them (`.../p6`).
- Blocked until G6's commit is merged: RUN-228, RUN-232, the manifest side of RUN-233 and 234, and every old line that needs a
  manifest of version 6: RUN-004, 069, 121, 129, 144, 147, 200, 201, 205, 206, 210, 225, 226, SETTLE-070, 085, 088, RULES-LIFE-004; W6's RUN-036.
- RULES-SETTLE-009, 057 and 058 name versions up to 3 or 4, so there may be nothing of them to show at 6; see FOR-INSPECTOR.md.
- Next: read `six.log`; `plants.py --report`; `plants6.py --report OUT WORKTREE`; then MARKS.txt (columns: program, version-less).
