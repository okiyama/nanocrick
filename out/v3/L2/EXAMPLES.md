# How the values of the worked examples were computed

`model/model.py` is a Python model of `rules-design.md`; no program or oracle code went into it. It is not independent of the plan: I had read `PLAN.md` and `five-bits-model.py` before I wrote it, and I wrote both the model and the text. An independent check is the inspector's work. It keeps the owed numbers twice, as the set of numbers an account has had and as bits moved on with each payment, and asserts that both agree after every payment.

| Check on the final text | Tool | Result |
|---|---|---|
| All version 3 worked-example requirement lines: the stream is built from the words of the line, every stated value compared | `model/lines.py <rules-specs.md>` | 72 lines, 1,609 values, 0 differences |
| The three tables of §10.4, read from the text; the bytes of T8; table and end of F21; the lines and ends of F22; the two line ends of F0; all 24 end-of-run rows of §10.3 | `model/final.py` | 532 values, 0 differences |
| The tool notices a wrong value: one stated value changed at a time in the requirement lines | `model/tamper.py` | 84 changes, 0 missed |
| The text before my changes (b5b6ad75) | `model/lines.py` | 51 lines, 1,046 values, 0 differences |

The other sentences and tables of F0 to F20 in the design are older text that I did not change. Not every value in them was read out of the design by a tool; the requirement lines of the same cases were.

| Example | Inputs | What decides it |
|---|---|---|
| F22 | amounts 4,100 / 3,000, and 0 / 0; purchase 600,000; 60 days | the amount named is the greater one, not the next one |
| T1 | numbers 1, 0 | one place behind |
| T2 | 6, 5, 1, 0 | five below is taken, six is lost |
| T3a, T3b | 9, then 15 or 16, then 10 | reach counts numbers, not payments |
| T4 | 0, 2 to 7, one a day | number 1 never comes |
| T5 | 0, 2, 5, 1, 4, 3 | gaps of different age |
| T6a, T6b | 1, then 0 at 24 Jan 23:59:59 or 25 Jan 00:00:01 | the due test |
| T7 | 1, then 0 on the next day | settlement steps between |
| T8 | 1 between a TICK and its CHECKPOINT, 0 after it | restart |
| T9a, T9b | 2, then 0 and 1 in either order | order does not matter |
| T10 | 1, 0, 0, 0, 1 | repeats |
| T11 | 65,534, 65,533, 65,529, 65,528 | the last numbers |
| T12 | 5, 3, 4; purchase 30,000 | the version 3 twin of payment case P11 |

`final.py` also runs T1 and T12 at version 2: 1,000 credited and the due test fails; 2,500 credited, as the text says.
