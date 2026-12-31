**Two models now play the whole first family of versions together (1 to 10, 12, 17, 20, 21 and the changed year). Every worked example passes on both, P24 and B19 included, and so do the readers' hand cases. I found no case that the text leaves open. Three example rows were false on the joined line and are corrected.**

# The joined model, part 1

On `cc/line` in `gym/card-year/third-model/joined/`. Nothing under `crates/`, `conformance/` or `gym/card-year/src`, `tests`, `oracle` changed.

| File | What it is |
|---|---|
| `joined_a.py` | Model A, driven by tables: each parameter, field, record kind, answer and settlement rule is a row with the versions it holds for |
| `joined_b.py` | Model B, written straight down: two stations for a request, one question per approval, interest from event to event, version 21 played as the version 20 record that says the same |
| `joined_examples.py` | plays every page of examples with the versions' own readers |
| `joined_cases.py` | the readers' hand cases |
| `joined_check.py` | `examples`, `cases`, `raised`, `compare` |

**One limit to know.** I wrote both models, from the requirement lines and with the authors' own models beside me. They say the rules in two ways, but they do not have two authors. The independent evidence is the examples and the authors' own models (below).

## Examples per version, on each of the two models

| Version | Page | Examples passed | Values |
|---|---|---|---|
| 4 | approval life | 34 of 34 | 1,342 |
| 5 | mid-year rule | 49 of 49 | 2,258 |
| 6 | stand-in | 72 of 72 | 2,006 |
| 4 to 5, 5 to 6 | year change | 33 of 33 | 1,161 |
| 7 | clearing in parts, reversal | 49 of 49, with P24 and B19 | 3,177 |
| 8 | interest | 69 of 69 | 2,391 |
| 9 | refunds | 67 of 67 | 2,641 |
| 9 | refunds with interest | 12 of 12 | 208 |
| 10 | front of the path | 35 of 35 | 1,105 |
| 12 | tokens | 40 of 40 | 1,093 |
| 17 | stand-in completed | 55 of 55, and 68 examples of version 6 played at 17 | 3,962 |
| 20 | entry limits | 46 of 46 | 1,664 |
| 21 | card numbers | 23 of 23 | 484 |

No example needs a ruling. Versions 1 to 3 have no page of their own; they appear only as neighbours in other pages and in the authors' streams.

**P24 and B19.** All values agree in both models (134 and 115 comparisons; the reader checks some values more than once, so these are not the 81 and 72 of the task). Raising each number of their results by one, 79 and 71 of them, is noticed every time.

## The readers' hand cases

15 cases, 480 values, all as the readers worked them out: a1, a2, b1, b2, b3 and c of `8-10-READER.md`; a, b, c and d of `12-21-READER.md`, with c in three cases and d at versions 12, 17, 20 and 21.

**One sentence of a reader is too short, and the text decides it.** Case b, row 4 (version 20): "the record leg is kept, and the step declines it with 15". By `SETTLE-014` the step declines only numbers below `window_next`, and a dropped request does not move that. So request 23 stays pending after the next step, and is declined by the first step after a later request has passed it. Both models do this, and the case states both steps.

## Example rows that were false on the line

| Place | Was | Now | Why |
|---|---|---|---|
| `front-of-path-examples.md`, F25 | `legs` 2 | 10 | from version 7 on a final part sets bit 3 too |
| `entry-limits-examples.md`, E35 | `R = 21` refused | `R = 11` refused | 21 is on the line |
| `stand-in-complete-examples.md`, S62 at version 17 | not said, so `flags` 1 | `flags` 3, in a new paragraph "What version 8 adds" | bit 1, `NO_GRACE`, is kept at a rate of 0 too |

The reader of version 10 (`front_examples.py`) now adds bit 3 for its own models, which have no version 7. The checks of the three folders still pass.

**For the next steps.** Other rows of this kind become false when their version joins: `R = 13` (tokens T39, entry limits E35), `R = 16` and `R = 18` (stand-in completed), `R = 19` (E35, card numbers N21), `R = 22` (N21).

## Mistakes found in the models

- **Both models:** at a cycle close they set the request count to 0 at every version. Version 4 must leave those bytes as they stand (run N5 of `SWITCH-034`). Corrected in both.
- Nothing else had to change in either model. Every other mismatch was in how a reader was set up, or was one of the rows above.

## The models against each other and against the authors' models

100 streams from each of the twelve version folders' own generators, 312,000 records in all: table and outputs compared after every record. **0 differences between A and B.**

At the end of a stream both were also compared with the author's model of that version. It differs only in fields of versions it was written without. A stream is left out of this second comparison once it has a record that the author's model cannot know. For version 21 only dead letters and the number file were compared.

These streams do not have late issuers together with parts and reversals. That is part 2.

## What part 2 starts from

1. **Streams with a network approval cleared in parts and taken back.** The set `standin-parts` is drafted in `standin-parts-lines.py` (`WORLD-675` to `-682`, `PROOF-1508` to `-1510`); its floor and the five wrong programs are in `steps/7-READER.md`, finding 1.
2. **Interest on a purchase that the network approved,** as streams. Two single cases pass now.
3. **W01 to W11** (`entry-limits-waiting-examples.md`, `PROOF-2439`) as streams on both models; then the page's rows become examples.
4. **The five stale vector files** (10, 12, 17, 20, 21), made again from the joined models. `PROOF-1835`, `-2415`, `-2482` and `-2497` ask for them.
5. **Two old vector scripts** no longer reproduce their streams: `front_check.py write` (F17) and `tokens_check.py write` (seeds 0, 2, 4). Cause not looked for.
6. Also open, and in no list yet: T1 to T14 and U1 of `stand-in-complete-examples-waiting.md`, which need exactly these models; the counts of `limited` and `resolved`; the mutation kinds of `WORLD-1805`, each played once.

## Not verified

- No wrong readings were planted in the joined models, so how much the checks would miss is not measured. The authors did that for their own models.
- Files of version 21 were tested through its examples (N17 among them) and at the end of its streams, not with kills in between.
- No stream here has late issuers with parts, reversals, interest or refunds.

## Rust document run

`proof-core` and `proof-errors` on the committed head, under the machine lock:

- f0302cba9d5b48c15b9d54612509aa625d92ec8c
- start Thu Dec 31 05:22:07 PM EST 2026
- test result: ok. 234 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 56.99s
- test result: ok. 74 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 160.74s
