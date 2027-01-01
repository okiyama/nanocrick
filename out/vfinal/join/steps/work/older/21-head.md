# Step 21: version 21, card numbers

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `8754e73d` (step 20) |
| The text's head | `98b5c0b0` on `cc/numbers-text` |
| Renumbered copy | `5500b8a4` on `cc/line-in-numbers-text` |
| **Head after** | **`@@HEAD@@`**, the merge |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle`, and not `BREAKS.md`, differs from `8754e73d`. Proof §6.6 is the same byte for byte. Outside the documents only scripts and vectors under `gym/card-year/third-model` changed.

## Questions left open

In each the reading was taken that changes least. The lines that carry it are named.

| # | Question | Reading taken | Other reading | Price of the one taken | Price of the other |
|---|---|---|---|---|---|
| 1 | **Do requests that the resolver or `card.edge` turns into dead letters count towards the leap of sixteen?** | Yes, as a lost request does. Card-numbers design §5.3 "Sixteen in a row", entry design §2.4 | They are taken out of the gap | Sixteen tries with numbers not issued yet put the account's next claimed request out of reach, until a proven one comes; nothing has to be lost on the way | `card.network` has to learn of dead letters it never sees: a count in a slot, or a message |
| 2 | **May a well-formed stream of version 21 hold such a gap?** | Yes. Card-numbers design §10; World §29, "A request out of reach", says what the properties judge then | The generator prevents it, as at version 20 | A stream that the generator calls well formed can have a request without an answer. In `resolved` the furthest claimed number is 7 above `network_next`, so no named set shows it | A condition in the generator that couples the draws of concerns 42 and 43 to those of the front |
| 3 | **Mutation kind 18 on a request with a claim** | W10 breaks as before; the pipeline drops the request, so counts differ | Kind 18 takes proven requests alone | A case where the answer is silence | Fewer targets, and another choice than for versions 1 to 20 |
| 4 | **Which version is the twin of?** `NUMBER-001` to `-004`, `-028`, `-048`, `OPS-451` to `-453`, `PROOF-2473` | Version 20, with all below it | Version 12, as the text had it | The author's models do not show it: they stand on 12 | The entry limits, the reach of sixteen and stand-in would not hold for a resolved request |
| 5 | **How do the kinds of versions 7, 8, 9, 17 and 20 read on a leg that names a number?** (65–94, 164–173, 188–193) | The edit is made on the resolved leg, and the number is worked out again: `WORLD-1805`, new | These kinds have no target at 21 | By reading only; no model has them | 46 kinds do nothing at the last version |
| 6 | **Manifest: versions 20 and 21 put lines at two of the same places** | Those of 21 first: directly after `number_misuse_permille`, and before `requests_stolen`. `WORLD-1686`, `-1687`, `-1791` | Those of 20 first | `WORLD-1686` and `-1687` each say "at 21 behind the line of `WORLD-1791`" | The same, turned round |
| 7 | **Does the set `resolved` have entry limits and thieves?** | No: the five limits and `stolen_permille` are 0. `WORLD-1778` | The defaults of version 20 | No named set tests limits behind the resolver; only the cases do | All counts of `resolved` new, with codes that no model of 21 has |
| 8 | **Does a request that finds no account get a late answer or an advice?** | No. `WORLD-1786` | — | — | A record about an account that nobody can name |

## What the fresh reader should look at first

1. **Questions 1, 2 and 3 together.** 6 of the 55 version 21 streams that `numbers_streams.py` draws for seeds 0 to 59 hold a claimed request that version 20 drops (seeds 3, 28, 50, 54, 56, 58); the author's models answer them. No example has one.
2. **`WORLD-1805`** and its table, world §29. It is the only line without a source in either text, and no program checks it.
3. **`early_number_permille` of `resolved`: 300 → 500** (`WORLD-1778`). The draw concern moved from 23 to 43, and at 300 only 4 of 46 numbers behind the first checkpoint were hit: the floor of five was just met with others. Every count of the set is new.
4. **`TOKEN-045` ends at 20**, but no example breaks it at 21. Eight of the other sixteen are broken by an example (below); `OPS-222`, `RUN-069`, `-121`, `-129` and the four of the proof leaf I judged by reading.
5. **Card-numbers design §5.3**: a claim with a wallet token that exists gets 9, one that nobody has gets silence. The sentence that the inspector asked for stands there and in tokens design §5.3.

## Numbers moved

ENGINE-OPS 140–143 → 451–454, SETTLE 95–109 → 321–335, RUN 245–260 → 511–526, WORLD 645–678 → 1771–1804, PROOF 1480–1538 → 2471–2529, RULES-NUMBER 1–50 unchanged. New: `WORLD-1805`. Mutation kinds 85–93 → 194–202 (139 in all; 174 to 187 name none yet), draw concerns 22–23 → 42–43, world property 24 → 40, defective subject D40 → D41. Engine section 25, world section 29, proof section 31.

4,405 requirement lines before, 4,584 after: 179 of version 21. None of either text is missing but the 28 that the final versions 10 and 12 had deleted (the same as at step 20). No marker changed.

## Written on older versions 10 and 12

The line's versions win. On the branch, version 12 still answered a wrong value with code 8, against the text's own `NUMBER-050`. Here both say dead letter. The author's class for that ("Closed") is gone from the scripts: the resolver refuses a leg first and works out the value for the leg without number.

## The old lines against version 21

**By script** (`checks/old_lines_v21.py`, `checks/j21.py`): 109 predicates from the words of older lines, tested at every record, TICK and checkpoint of 20 examples; 120,135 tests. **No line that is open at version 21 is broken, if it is read of the resolved record.** Three are broken when read of the record as it comes (the value of a leg, `WIRE-088`, `WIRE-092`); the paragraph "The resolved record" says how they are meant. Lines that end below 21 are broken as wanted: `TOKEN-005`, `-007` to `-010`, `-013`, `OPS-352`, `SETTLE-078`, and `WIRE-083` for an opening.

- `j21.py` puts version 21 over the scratch model of 7, 10, 12, 17 and 20. All 484 values of the 23 examples agree but one row of N21, where the model accepts any `R`.
- Interest and refunds are not in it. Lines that compare two runs, and those of the world and proof leaves, I read.

## Lines ended twice

None of the 17 lines ended here had an end already: seven of `RULES-TOKEN`, `OPS-222`, `OPS-352`, `SETTLE-078`, `RUN-069`, `-121`, `-129`, `PROOF-050`, `-083`, `-088`, `-435`. `OPS-214` and `-218`, which the text ended at 20, had ended at 16 since step 17; their successor `OPS-352` ends at 20 in their place.

## Pieces settled by hand

142 conflicts: `merge_help.py` settled 98; the other 44 by hand, without a helper: world design 23, rules design 6, world specs 5, engine specs 3, proof design 3, engine design 2, tokens specs 1, `tokens_docs.py` 1.

## Sentences changed for meaning

@@MEAN@@: @@OWN@@ lines of version 21, @@OLD@@ lines of the line, and @@DES@@ sentences of design documents, decisions and examples. Annexes 1 and 2 have each with its old and new words. In @@LISTS@@ more lines 21 was added to a list or a range alone.

## Checks

| Check | Result |
|---|---|
| `joined_check.py --landed 1,…,12,17,20,21 --read` | no errors; 55 lists and 7 sentences to read. Five places were wrong and are corrected: a heading and a table row of proof §30, `HR-23`, and `WORLD-1017` and `-1019`, which speak of 12 alone |
| `numbers_docs.py lines`, `facts`, `planted` | ok; 4,584 lines, 17 end at 20; 92 places, 140 numbers and names, each change noticed; 59 of 59 rows |
| `numbers_check.py examples`, `raised`, `planted`, `vectors`, `bits` | 23 of 23 in both models, 484 values; 220 rows and 280 numbers changed, all noticed; ok; 40 numbers and 40 vectors, 0 differences; 768 bits, all refused |
| `numbers_check.py compare 40`, `twelve` | 40 streams, 0 differences, 0 violations; 34 examples of version 12, 8 come out otherwise, as the document says |
| `numbers_mutations.py 6`, `together` | 93 kinds, 640 applications, none short; every kind has a target |
| `numbers_kills.py` | 11 streams, 25,271 runs with no kill, one or two; 0 wrong; each of the 15 planted faults gives wrong runs |
| `numbers_world.py` | with 500: every kind has its targets and breaks what the table says; message numbers without a gap; without use of numbers the records of version 12 |
| `entry_docs.py`, `entry_check.py`, `entry_waiting.py`, `entry_world.py` | ok; 46 of 46, 1,664 values; 100 vectors, 0 differences; 149 values |
| `complete_docs.py`, `complete_check.py` | ok; 100 vectors, 0 differences |
| `tokens_docs.py`, `tokens_check.py`, `tokens_world.py` | ok; 40 of 40, 1,093 values |
| `front_docs.py`, `front_check.py`; `standin_docs.py`, `standin_check.py` | ok; 35 of 35, 1,105 values; 72 of 72, 2,006 values |
| `change_docs.py`, `refunds_prose.py`, `parts_prose.py`, `interest_prose.py` | ok |
| Rust, `proof-core` and `proof-errors` | @@RUST@@ |

## Not verified

- **No model of the tree has version 21 on versions 7 to 9, 17 and 20.** The author's two stand on version 12.
- **`vectors.json` of versions 20 and 21 cannot be given to a program that holds the whole line.** Played on the scratch model (`checks/vec20.py`, `checks/vec21.py`), 68 of 99 streams of version 20 and 21 of 40 of version 21 end otherwise (byte 38 of the APPROVAL slot, the bytes of versions 7 and 17), and 5 and 2 have parameters that version 17 refuses. The files now say so. `PROOF-2415`, `-2482` and `-2497` demand these files of the pipeline: the vectors have to be made again with the joined model before a code lane uses them. This also holds for step 20, whose page did not have it.
- Questions 1 to 3 have no example.
- The counts of `resolved` have no late answer, no part, no reversal, no refund.
- `numbers_check.py compare` ran over 40 streams, not the author's number; `misreadings` was not run after the join.
- The 98 pieces that the script settled were checked by the scans and the document scripts; I did not read each again.

## Changes to scripts

- `card-numbers/`: `numbers_a.py`, `numbers_b.py`, `numbers_check.py`, `numbers_examples.py` as said under "older versions"; three planted readings in place of those on code 8; `numbers_world.py`, `numbers_mutations.py`, `numbers_docs.py`: numbers of the kinds, the value 500, patterns of the joined text. Both models wrote `vectors.json` again and agree.
- `entry-limits/entry_docs.py`, `entry_check.py`, `tokens/tokens_docs.py`, `stand-in-complete/complete_docs.py`: versions, counts, "17, 20 or 21". `entry-limits/vectors.json`: the head alone.

## Clock

Start 14:38:43, merge committed @@END@@. No suspend in between. No helper.
