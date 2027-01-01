# The joined models' second part, landed

Branch `line` in a clone, for `cc/line` by fast-forward. Not pushed.

| | Commit |
|---|---|
| Head before | `9fa2e703` (step 13) |
| The model's branch | `9f23718f` on `cc/line-model` |
| **Head after** | **`4503fa7d`**, the merge |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `tests` or `oracle` is changed.

## What landed

| What | Where |
|---|---|
| The second part as its page describes it (`model-task/PART-2.md`) | `gym/card-year/third-model/joined/`, five `vectors.json` |
| **Versions 11 and 13 in both joined models.** `VERSIONS` is 1 to 13, 17, 20, 21 | `joined_a.py`, `joined_b.py` |
| My three notes: refused-version rows use `R = 25`; `VERSIONS` has 11 and 13; `REFUND.debit` is a field from 11 on | the same |
| One page of 34 examples where versions meet: M1 to M8 for the eight misreadings that no example noticed, W01 to W11, T1 to T14, U1. Read by `joined_rows.py` from the page itself, each value raised by one and noticed | `rules/versions-together-examples.md` |
| The waiting pages and their two readers are gone. No "stale" mark is left | — |
| The set `standin-parts` with the three changed values, its fixture and its place in two attacks | `WORLD-675` to `-682`, `PROOF-1508` to `-1511`, world design §15.1 |
| The thin spots, as an open point | proof design §17.3 |
| `PROOF-676` to `-699` set aside. By search nothing on the line defines or cites one | `ID-PLAN.md` |

Two repairs beside it. The list of named parameter sets in world design §2 said "Ten" and had seventeen, without `resolved`; it now has all eighteen in the order of their versions. The `vectors` and `write` commands of five folders (front of the path, tokens, stand-in completed, entry limits, card numbers) compared with the folder's own models; the files now hold what a program with every version gives, so the commands hand over to `joined_vectors.py`.

## Examples on both models, by version

Both models give every value. None differs.

| Version | Examples | Values |
|---|---|---|
| 4 | 34 | 1,342 |
| 5 | 49 | 2,258 |
| 6 | 72 | 2,006 |
| change of year, 4 to 5 and 5 to 6 | 33 | 1,161 |
| 7 | 49 | 3,177 |
| 8 | 69 | 2,391 |
| 9 | 67, and 12 with interest | 2,641 and 208 |
| 10 | 35 | 1,105 |
| **11** | 97, and 11 beside a refund | 4,739 and 54 |
| 12 | 40 | 1,093 |
| **13** | 82 | 8,596 |
| 17 | 56 | 3,962 |
| 20 | 46 | 1,664 |
| 21 | 23 | 484 |
| versions together | 34, and W, T, U again at 20 and 21 | 528 and 459 |

**Version 13 beside later versions runs on two models.** Its 82 examples pass on both at 17 and 20, J1 to J3 (62 values) as well. The 97 and 11 examples of disputes pass on both at 12, 13, 17 and 20.

## Other checks

| Check | Result |
|---|---|
| `joined_check.py examples`, `later`, `cases`, `raised`, `compare 5` | ok |
| `joined_rows.py raised` | 311 values on each model, all noticed |
| `joined_hand.py` | 27 cases, 400 values |
| `joined_least.py` | every misreading is noticed by an example or a case |
| `joined_vectors.py check`, `against` the branch | 320 vectors, 0 wrong; only the named parameters are new |
| `joined_world.py` | 806 s, as in `PART-2.md` |
| `joined_kills.py lives`, `steps` | ok |
| The document checks of every version, `joined_check.py --landed 1,…,13,17,20,21` of the notes | ok, no errors |

`joined_misread.py`, the full table of 103 planted misreadings, was not run again after 11 and 13 went in. What it rests on is `PART-2.md`.

## Thin spots

- No generated world has the rules of 10 to 21 beside silent issuers, parts and refunds.
- Few streams charge interest in a cycle in which the rule of another version acts.
- `joined_streams.py` does not know 11 or 13. Beside other versions these two run on examples and on the runs of `joined_check.py beside` (next commit) alone.
- Model A works out the kept book of disputes with the class of the disputes folder, and model B builds on that folder's second model. In the book itself the joined pair is no more independent than the folder's own.
- Both models, and 11 and 13 in them, were finished by one agent after a hand-over.
- The world's figures for `standin-parts` come from the Python generator. No Rust generator has made the set, and no Rust program has run one of the 34 examples.
