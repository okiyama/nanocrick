# DISAGREEMENTS: model A against `approval-life-examples.md`

`score.py` plays all 52 examples (L1 to L21, P1 to P13, R1 to R15, X1 to X3) and compares every stated field, intake outcome, statement and refusal, and also evaluates the invariants at each midnight: 1,807 values, `score.log`.

**Equal: 52. Not equal: 0.** The model was not changed after the examples were opened (`before-examples.sha256`). A copy with one wrong value in L7 and one in P13 is reported as two examples not equal, so the comparison does look.

No misreading, no error in an example. What remains is in the text, and the examples do not show it:

## 1. `STMT-027` contradicts version 5 (F1): error in the specs

`STMT-027` holds for `R = 5`: it names no version and the table of `approval-life-specs.md` does not replace it. It wants `purchases` to be the sum of `APPROVAL.posted` over the approvals posted since the last statement. Take P13 with `DAYS = 60` (approval slot 9), on to the second cycle close:

| | statement 0 | statement 1 |
|---|---|---|
| `LIFE-076` and `STMT-018` (model) | 12,000 | 18,000 |
| `STMT-027` as written | 12,000 | `posted` = 30,000 |

`INV-003` decides for the first row: `new_balance` 32,500 = 12,000 + 18,000 - 0 + late fee 2,500. With 30,000 the sum would be 44,500. P13 stops at `DAYS = 31`, one statement, where both lines give 12,000; its closing remark ("the second in the cycle after it") agrees with `LIFE-076`. Mend: add `STMT-027` to the table as replaced for `R = 5`, with a line that sums the amounts `d` of `LIFE-076`, and give P13 its second statement.

## 2. `STMT-025` against `LIFE-077` (F2): fork in the text

`STMT-025` wants every clearing the step posts in `purchase_count`; `LIFE-077` adds 1 per approval and step. P3 (two parts, count 1) and P11 (32 parts, count 1) take `LIFE-077`, as the model does, but neither runs to a statement, where `STMT-025` would ask for 2 and 32. Mend: replace `STMT-025` for `R = 5` in the same way.

## 3. `INV-019`, `INV-020`, `INV-021` do not know the new invariants (F3, F4): gap

`LIFE-107`, `-109` and `-112` hold at clean barriers only, but the lines that keep a checker from reporting such invariants at an unclean barrier name V14, V15, V16 and V21 alone. Nor does a line say which of `LIFE-100` to `-115` a checker evaluates from one table. Every CHECKPOINT of the examples follows a TICK directly, so none is unclean.

## Forks that no example separates

- F6, the truncated second at the edge of the term: every TICK of the examples is on a full second.
- F7, the term counted from `request_s`: in every example that expires, the request and the confirming TICK have no day boundary strictly between them, so both starts expire at the same step. L13 only rules out the time of the decision. An example with the TICKs of some days missing before the confirm would settle it.
- F9, two final parts in one window (`legs` 15, `flags` 0): P9 has them in two windows (`flags` 6).
- F15 for a `REVERSED` approval, F16 for a slot never requested, F17: no example.

F8 (P10), F10 (R7), F11 (P6, R10), F12 (P10), F13, F14 (R8, R9) and F15 (R5, R15) are settled by examples, each as the model reads it. P10 shows the wide effect of F8: `AFTER_END` stands on an approval that never was open.
