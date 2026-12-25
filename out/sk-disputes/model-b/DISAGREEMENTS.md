# DISAGREEMENTS, model B against `disputes-examples.md`

`python3 score.py` (run in this folder): 39 examples equal, 0 not equal (E1 to E3, G1 to G36; 1,312 values, plus DV1 to
DV10 and DV13 at every midnight of every run). No mismatch, so there is nothing to classify. `model.py` and `FORKS.md`
were not changed after the examples file was opened.

The scorer skips CHECKPOINT records (they change no slot) and does not compare `cycle_purchases` or `cycle_payments`,
which the examples do not list. E2's table is checked as date arithmetic only; G9, G10 and G34 run the rule.

## What agreement does not cover

One rule at a time was changed in a copy of the model and the examples rerun (`scratch/sk-blind-b/mut/mutate.py`).
These changes leave all 39 examples equal, so no example pins the line:

| Line | Changed to | Input that would pin it (`probe.py`; cycle day 1, items bought 1 January) |
|---|---|---|
| DISP-055 | `f(c)` never zeroed | items 600,000 and 100,000, first claimed 26 Jan; pay 2,500 on 24 Feb: req(1) = M(100,000, 0) = 2,500, `past_due` 0 (with f = 3,000 it is 4,000 and 1) |
| DISP-063 | `q` without `X` and `W` (or without `W`) | items 300,000, 297,000, 3,000; claim the first 10 Jan, the second 26 Jan, uphold the second: `fee_credited` 500 (0 without `X`) |
| DISP-064 | no "less the sum over the other disputes" | items 599,000 and 1,000, both claimed 26 Jan, upheld 27 and 28 Jan: `fee_credited` 2,000 and 1,000 (3,000 without the subtraction) |
| DISP-063 | `P > q` for `P >= q` | item 600,000, pay 2,500 on 20 Jan, claim 500,000 on 26 Jan, upheld: `fee_credited` 3,000 (500 under `>`) |

Changes the examples do detect: lapse before the due test (G3 and others), count needing `opened_day < due_day` (G23),
counting open disputes only (G1 to G3), late at `>= cut_day + 60` (G9, G34), verdict needing `resolve_by > last day` (G5,
G7), `W = 0` (G7, G8, G28), whole fee kept when `P < q` (G27), refused disputes blocking a duplicate (G13), ended ones not
blocking (G16).
