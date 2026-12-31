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

**Second look (`ad75ea3f`).** `cardrules/v23.py` now has `CHARGEBACK-128` and `-129`; the scripts expect that commit in `tm2/`.

| File | What it does |
|---|---|
| `again.py`, `againfuzz.py N` | a withdrawn claim made again: RB57 and further cases, then random streams |
| `draw.py`, `five.py`, `plants.py`, `plantm.py` | the draw of old lines; new wrong values; the first 40 again |
| `pair.py`, `onnew.py`, `onnew.patch` | a chargeback beside two claims; the author's model A over the disputes model of `df5829d6` (patched copy in `tmj/`) |
| `bars.py`, `vi5.py`, `falsepos.py` | "an open chargeback bars a claim"; the `VI5` stream on three bases; the author's checker on my streams |

**Third look (`89e4048e`, in `tm3/`).** `onnew3.py` and `onnew3.patch` (`CHARGEBACK-129` over `d7646ce1`), `dv11.py 11|23`, `silent3.py` (VB14, VB15), `five3.py` (wrong values in unread lines).
