# Corrections of lane P5d after its inspection: `cc/v5-change`

Work list: `INSPECT.md`. Scripts, plants and logs: `fixes/`. Base `78a4db83`. Scratch clones: `~/projects/cy-scratch/fixchange.QBJc/` (`run` clean, `plant` with `fixes/plants.py`).

State (2 January 2027, 02:50), head `36c1c25b`

| | Commit | Shown by |
|---|---|---|
| Finding 1 | `80af158e` | open: soak (`fixes/soak.sh`), plants LATE-STAGES and COUNT-AT-ONCE |
| Finding 2 | `38601d39` | open: ORACLE-IS-T0 |
| Finding 3 | `51f1e3f4` (test, red), `5ee83aae` | red run `fixes/red-012.log`; open: MISSING-TABLE-IS-EQUAL, NO-TABLES-NEEDED |
| Finding 4 | `5b4d79b1` | open: the lib tests `limit::` read the page |
| Cost | `c101e763` | open: times alone before and after |
| Finding 5 | `36c1c25b` | first pack of plants red, each for its reason (`fixes/plants-summary.txt`); packs 2 to 4 running; ORACLE-IS-T0 to run again with the head's test |

Then: one whole leg and release `settle` alone, the suite at `fast` and `release` with the head in the log.
