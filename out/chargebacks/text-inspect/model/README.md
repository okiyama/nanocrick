# Model and scripts of the inspection of rules version 23

Python 3, standard library only. `cardrules/v23.py` is written from the text alone; `model.py`, `records.py` and `v11.py` beside it come from the inspection of version 11. The scripts hold absolute paths to a scratch copy of the branch (`tm/`, `pl/`) that may be gone: put a checkout of `77cde989` in its place and change the paths first.

| File | What it does |
|---|---|
| `stated_v23.py`, `sums.py` | the examples of the text against `cardrules`; the ledger of four holders (`money.py`) on them |
| `three.py`, `gen.py N FIRST` | my model and the author's two on random streams, with restarts and sums |
| `fixbase.py`, `onfixed.py -f`, `gencmp.py` | the disputes rules of `d68ac8cf` under version 23 |
| `oldlines.py` | finding C1, on the author's own worlds |
| `c1.py` to `c3.py`, `cases.py`, `edges.py`, `why.py` | finding C2, small cases, the edges of the terms |
| `joined.py LEN` | one purchase with refunds, every order of events |
| `gap.py`, `places.py` | three places for what a due test leaves out |
| `silent.py` | the wrong programs that pass every invariant, and further checks for them |
| `plants.py`, `plantm.py` | errors of my own |
| `lines.py` | ids, changed lines, collisions |
| `hand.txt` | values worked by hand before any model ran |
