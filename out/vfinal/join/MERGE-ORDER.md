# Joining the eighteen texts into one line

Order of the line, as decided: **5, 6, the year change, 7, 8, 9, 10 … 24.** Every branch comes on by a merge of its renumbered commit `join/<branch>` (see `ID-PLAN.md`). The whole of it was tried once, mechanically, in a scratch clone; no meaning was settled there.

## What renumbering gains, and what it does not

It takes away every number that means two things. It does **not** make fewer conflicts: git conflicts where two texts change the same old line or add at the same place, whatever the numbers say.

| Merge | Conflicts before | Conflicts after | Files | Left for a hand after | To read after | Errors before | Errors after |
|---|---|---|---|---|---|---|---|
| 6+7 | 136 | 136 | 11 | 50 | 117 | 173 | none |
| 6+7+8 | 80 | 76 | 10 | 6 | 106 | 186 | none |
| 6+10 | 6 | 6 | 4 | 2 | 2 | 5 | none |
| 6+10+12 | 4 | 4 | 4 | 0 | 3 | 5 | none |

`Errors` are ids, kinds, concerns, world properties, ranks and sections defined twice, or cited and not there.

### The whole line, after renumbering

| Merge | Files in conflict | Conflicts | Settled, no reading | Settled, to read | Left: bounds | Left: other | Errors of `joined_check` | Seconds |
|---|---|---|---|---|---|---|---|---|
| 6-year-change-text | 0 | 0 | 0 | 0 | 0 | 0 | none | 7 |
| 7-v7-text | 11 | 137 | 45 | 117 | 11 | 40 | none | 17 |
| 8-v8-text | 10 | 78 | 24 | 106 | 4 | 2 | none | 9 |
| 9-v9-text | 13 | 134 | 59 | 132 | 19 | 19 | none | 12 |
| 10-fop-text | 10 | 114 | 38 | 109 | 14 | 16 | none | 17 |
| 11-v11-text | 10 | 129 | 58 | 128 | 29 | 13 | none | 34 |
| 12-v12-text | 10 | 101 | 39 | 105 | 12 | 11 | none | 20 |
| 13-v13-text | 13 | 154 | 83 | 146 | 21 | 18 | none | 16 |
| 14-v14-text | 9 | 125 | 53 | 131 | 16 | 12 | none | 50 |
| 15-pay-text | 9 | 151 | 80 | 146 | 33 | 17 | none | 53 |
| 16-rate-text | 13 | 161 | 72 | 148 | 10 | 52 | none | 30 |
| 17-standin2-text | 12 | 52 | 69 | 11 | 18 | 10 | none | 21 |
| 18-openings-text | 12 | 135 | 69 | 139 | 19 | 19 | none | 24 |
| 19-acq-text | 15 | 162 | 91 | 152 | 37 | 21 | none | 22 |
| 20-entry-text | 8 | 102 | 45 | 95 | 26 | 9 | 1 | 7 |
| 21-numbers-text | 11 | 135 | 55 | 146 | 16 | 15 | 2 | 25 |
| 22-statement-text | 11 | 52 | 47 | 8 | 13 | 25 | 2 | 19 |
| 24-changes-text | 12 | 164 | 96 | 130 | 31 | 29 | 2 | 28 |
| **all** | | **2086** | **1023** | **1949** | **329** | **328** | | **410** |

The trial line starts at version 6 alone. Version 6 on version 5 was tried apart: 22 conflicts on `cc/v5` and 29 on `cc/v5-join`, nearly all markers, 1 left for a hand in each (the paragraph on grades in `card-year-design.md`); on that base step 7 will meet some more markers. Version 23 has no commits of its own yet. One of the two errors was a false alarm of `joined_check.py`, mended since; the other is the entry lane's: `entry_docs.py` cites `PROOF-1516`, which its leaf does not have yet.

**Read these counts as a lower bound for the hand work.** In the trial what was left was settled with the later version's text, which is wrong as a text; a later merge then meets a line that a person would have written otherwise. Three texts use a name for their version number (`RV`, `PV`, `R_STATEMENT`); for the trial I had put the numbers in. Without that step the merge of version 16 leaves 195 pieces instead of 62, and 18 and 19 leave 159 and 174 instead of 38 and 58.

## The classes of conflict

| Class | Who settles it | In all |
|---|---|---|
| **1. Both added at one place, or changed neighbouring lines** (`append`, `beside`, `marker`) | `merge_help.py --write`; line's text first | 1023 |
| **2. Both changed one line at different words, or both added to one list of versions** (`words`, `list`) | `merge_help.py --write` proposes, **a reader reads each** | 1949 |
| **3. Both ended the same old line, each at its own version** (`bound`) | by hand: the old line keeps the *earlier* end; the later version's own line has to be rewritten to start from the version now below it | 329 |
| **4. Both added a clause at one place of a sentence**, or it is a true contradiction (`other`) | by hand | 328 |

Class 3 is where rules can go wrong without any mark. Version 8 ends `LIFE-072` at 7 and writes what holds "from 8 on"; version 13 ends it at 12 and writes what holds "from 13 on", *on the text of version 7*. Both new lines are conflict-free, both hold at 13, and they may ask for two things. **72 old lines are ended by two or more texts** (59 by two, 11 by three, 2 by four), by later version: 7: 5, 8: 2, 9: 7, 11: 10, 13: 2, 17: 18, 18: 2, 19: 10, 20: 1, 21: 1, 22: 24, 24: 5. The worst are `SETTLE-069` to `-072`, `STMT-045`, `INV-004`, `-036`, `-037` (9, 11, 22), `WIRE-007`, `-030` (9, 11, 22, 24) and `LIMIT-042` (6, 8, 9). The search looks for the usual wordings of a bound and can miss others. A line that a lower version ended and a later one never saw shows no conflict at all: that is what "untrue once version N exists" in the inspections is about.

True contradictions I met in the pieces I read (steps 7, 9, 10, 11 and 13, the requirement lines only): "No rules have the number 6"; `R` "5 or lower" against "6 or lower" (`WIRE-110`, `LIMIT-006`, `-037`); `INV-008`, `LIFE-027`, `-034`, `-037`; the balance's floor and ceiling (`REFUND-024`, `INTEREST-018`); the free bytes that one version calls zero and the next one uses (`INTEREST-068`, `LIFE-051`, `-056`, `WIRE-106`).

## Before the first merge

1. **Fix rounds first.** The inspections of versions **7, 9, 11, 12, 16, 17, 18 and the year change say "do not merge"**, nearly always for a few words in two or three lines; 6, 8 and 10 say "merge" (8 on condition that 7 is repaired). 13, 14 and 22 had no inspection page when I looked at 19:05, and 15, 19, 20, 21, 23, 24 were still being written. Version 7 owes one requirement line (start of the term, will take `LIFE-117`); **repair it on `cc/v7-text` only**: 8, 9, 11, 13, 14, 15, 16, 18, 19, 22, 23 and 24 get it through the line.
2. In those rounds: `RV`, `PV`, `R_STATEMENT` become 16, 15 and 22 in the documents; `HR-M10` on become `HR-W1` on in 22; a ruling on `HR-Y1` to `-Y5`, which the year change and payments both define.
3. The base. `cc/v5-join` (`cad10849`) is four commits ahead of `cc/v5`. They change markers `[ ]` to `[x]` and a few sentences in seven shared files and add no id. Step 6 has to start from whichever of the two is closed by then, and later commits of version 5 come in by a merge of their own, not by a repeated step.
4. Refresh the plan, apply and verify all branches with one version of the script.

**Commits that a step has to pick up:** version 6 at `0228d4dd` or later (version 10 and 12 were written on `11759274`, two commits before; the year change and 17 on `792f11d5`, one before). These come with step 6 and need nothing at the later steps but this: `WORLD-536` to `-538` hold at 10 too, so version 10's `WORLD-869` keeps only its clause on advices, and `WORLD-892` and three rows of its table of exceptions can go (old numbers 554 and 577). A fix round of a base that comes after others were written on it is handled: `renumber.py` makes the older fork an ancestor of the renumbered head, tried with an invented fix of version 7 and version 8 on top (merge clean, the new line there once).

## The steps

**No two finished texts are free of shared files**: each changes the same nine documents (`card-year-design.md`, rules, engine, world and proof design and specs). So the merges are serial. What can run beside each other:

- **Per branch, any time, all at once:** fix round, names to numbers, `apply`, `verify`, reading the script's report (up to 17 places), making the counts of kinds right.
- **Per step, rehearsed ahead:** the trial line has a branch `step-N-…` for each state. While step N is being closed, others can already write the class 3 and 4 texts for N+1 and N+2 against it, as a list "id → joined line".
- **Inside a step, four agents by files**, no overlap: (a) `rules/` with the area's leaves; (b) `world/`; (c) `proof/`; (d) `engine/`, `card-year-design.md`, `decisions/`. One of them commits.
- **The models**, one agent, one step behind the text.

| Step | By hand after the script, beside classes 2 to 4 | Lists to work from (`out/…`) |
|---|---|---|
| 6 | Markers from version 5; Rust tests that take 6 for unknown | `v6/text-inspect/INSPECT.md` "Collisions", "Rust" |
| year change | Nothing conflicts. Its fix round bounds 20 more old lines first; the same lines are met again at 7 and 17 | `year-change/text-inspect` B1, "What will collide" |
| 7 | "No version 6"; kind 7 and bit 2 of `legs`; compared with 6, not 5. **A rule is missing**: a reversal, or a part, for a stand-in approval that was not advised yet | `v7/text-inspect` "What becomes untrue once version 6 exists" |
| 8 | `INTEREST-012`, `-013`, `-039`, `-068`, `-077`; vectors change with every request | `v8/text-inspect` "What becomes untrue …" |
| 9 | Range of the balance, order of a step, forms of V2, V3, V13, V20; interest on refunds | `v9/text-inspect` "Sentences that become untrue …" |
| 10 | A reversal, a part and a refund carry no presentation: a sentence each; byte 1 of APPROVAL | `fop/text` "Meeting the neighbours" |
| 11 | Slot order; "8 to 10"; a refund after a credit leaves the money twice with the cardholder: **a ruling is needed** | `v11/text` "Shared-file changes", item 11; `v11/text-inspect` "Merge collisions" |
| 12 | Three-digit patterns in the checkers (`WORLD-1000` is reached here); reversal and refund of a virtual card: a sentence and a case each | `tokens/text` §12 of the design; `tokens/text-inspect` "What will collide" |
| 13 | Terms of holds; the examples W1 to W31 are not world properties | `v13/text` "Shared-file changes" |
| 14 | `slot_count`; stands on 9, meets 11 (money returned twice) | `credit-balance/text` "Shared-file changes" |
| 15 | `slot_count`, another address for payments; every later text that names a payment (16, 18, 22) was written without it | its page was not finished |
| 16 | `slot_count`; "beside version 8" becomes "beside 15"; how a payment is divided once refunds and disputes lower a balance | `rate/text-inspect` "What will collide at merges" |
| 17 | 18 lines ended twice; stand-in lines that end at 16 | `standin2/text` "Shared-file changes" |
| 18 | "7 or 18" in 113 lines; no refusal of 8 to 17 any more | `openings/text-inspect` "What collides at the merges" |
| 19 | `slot_count`; `REFUND` lines ended at 18 | `acquirers/text` |
| 20, 21 | Written on 12 and still moving | their pages were not finished |
| 22 | 24 lines ended twice; the rules version below it is 21, not 8 | `statement/text` "Shared-file changes" |
| 24 | 5 lines ended twice; text minutes old | `account-changes/text` |
| 23 | no text when I looked | – |

At **every** step besides: the version lists that `joined_check.py --landed … --read` prints (they grow from 61 at step 7 to about 400 when nobody repairs them, so repair them at once); counts in words ("Seven rules versions", `[u32; 8]`); `slot_count` and the hand-worked slot numbers in examples; the row of the version in `rules-design.md` §1, `card-year-design.md` §8 and the facet table.

### The models

This is as much work as the text. Each lane's two models are classes on top of the model they were written on: `front_a` on `standin_a`, `refunds_a` on `parts_a`, `acquirers_a` on `refunds_a`. After the merge the *documents* say that version 10 contains 7, 8 and 9, while its *model* knows nothing of them. So each step has to put the version's models on the models of the step before, settle where both override one method, and write `vectors.json` again. Until that is done no program has ever run the joined rules, and "the examples pass" means only that each version is right alone.

### What renumbering breaks on purpose

Concern numbers and kind numbers feed the generator, so moving them gives another stream. I ran it: `interest` now has 213 statements with interest where its page says 230, and `presented` has 4,226 records where the text says 4,229. I did not judge the floors. Record counts, floors, digests and the counts of kinds in the text have to be written again at each step. They change anyway when a version comes to contain the ones before it, so do it once, after the models.

### Rust tests that read documents or count versions

No step changes Rust, but these notice: `tests/proof-errors.rs:164` (table in proof §6.6) and `tests/proof-core/versions.rs:606` (world lines with scale `release`) **read documents while they run**: run both after each step. For the code lanes, not for this join: `tests/run-start.rs:1045`, `:1063`, `:1377` (6 is refused) and `:1536` (9 is refused) on `cc/v5-join`, `tests/proof-core/versions.rs:108` (12), and the lists in the "Rust" parts of the inspections of 6, 7, 11, 12 and the year change. Use a number above 24 for "unknown" once.

### What closes a step

1. No conflict mark, and not one piece settled by `--take-new`; `joined_check.py CLONE --landed 1,…,N --read`: 0 errors, and nothing left under "to read" that names N or a version below it, but for true sentences.
2. The lane's `lines_check.py`, `sections_check.py` or `*_docs.py lines`, from a copy with another path and base. 
3. `examples`, `planted`, `vectors` of this lane and of the lanes below, on the joined models; then `facts`.
4. The two Rust tests above.
5. A fresh reader for the pairs of class 3: for each old line ended twice, which line holds at each version from 5 to N, and is there exactly one.

### The lanes' own checks after renumbering

Each ran on a scratch clone of the renumbered branch.

| Branch | Result |
|---|---|
| 7, 8, 9, 11, 13, 14, 15, 16, 18, 19, 22, 24 | `lines_check.py` prints the same as on the original branch but for the numbers; so does `sections_check.py`, but for one section in 15 and one in 16, a fault of the script that is mended now |
| 7 | `parts_check.py` `examples` 47 of 47 (65 s), `planted` (9 s), `vectors` 160, 0 differences (77 s); `parts_prose.py` right (30 s); `parts_world.py` ran, with another stream (244 s) |
| 8 | `interest_check.py` `examples` 68 of 68 (198 s), `planted` (7 s); `interest_prose.py` right (192 s); `interest_world.py` ran, with another stream (335 s) |
| 9 | `refunds_check.py examples` 62 of 62 (245 s); `refunds_prose.py` right (72 s) |
| 10 | `front_check.py examples` 31 of 31; `front_docs.py lines` ok, `standin_docs.py lines` ok; **`front_docs.py facts` fails**, rightly: the counts of kinds and the numbers of the changed stream; `front_world.py` was stopped by my limit of 540 s |
| 12 | `tokens_check.py examples` 40 of 40; `tokens_docs.py lines` ok; **`facts` fails** for two counts of kinds and the numbers of the changed stream, and for nothing else (382 s); `tokens_world.py` ran (502 s) |
| 14 | `credit_prose.py` fails with one number not noticed, and does the same on the original |
| 17 | `complete_docs.py lines` ok, `facts` ok (68 s) |

Times are at a machine load of 45 to 75.

## Two tracks instead of one

Versions 10, 12, 17, 20 and 21 grew on stand-in; 7, 8, 9, 11, 13 to 16, 18, 19, 22 and 24 on approvals in parts. Since the numbers are fixed by the plan and not by the order of the merges, each family can be joined by itself, at the same time, and the two lines joined once. I tried that too:

| Way | Merges in all | Longest chain of merges | Conflicts | Left for a hand | To read |
|---|---|---|---|---|---|
| One line | 18 | 18 | 2086 | 657 | 1949 |
| Two tracks from the year change on (10, 12, 17, 20, 21 beside 7, 8, 9, 11 …), then one join | 18 | 14 | 1924 | 624 | 1743 |
| **One line to 10, then 12, 17, 20, 21 beside 11, 13, 14, 15, 16, 18, 19, 22, 24, then one join** | 19 | 15 | 2148 | 665 | 2030 |

**I recommend the third.** Versions 6 to 10 are whole first, which is what the next code lanes need, and after that two groups work at once. It saves about a sixth of the chain and hardly any hand work. The price: everything between the two families (a refund of a virtual card, a dispute after a stand-in approval, an entry limit and an estimate) is judged in the last join alone, and the last join has to be read by someone who knows both. If that is too much at one place, stay with one line. In the first way version 12 is merged directly and brings 10 with it, hence the same number of merges. Splitting the longer track again (11, 15, 16, 22 beside 13, 14, 18, 19, 24) looks possible; I did not try it.

## Estimate

Measured: the scripts. Applying and verifying all 20 branches took 4 minutes with two processes on a machine at load 55; merge, sorting and check take under a minute for a step. Counted: 657 pieces for a hand, 1949 to read, 72 lines ended twice. **The hours are my judgment, from those counts; nobody has done one step by hand yet.**

| Work | Agent-hours |
|---|---|
| Classes 2 to 4, version lists, "untrue" lists: 1.5 to 3 for each of 17 full steps, less for 8 and the year change | 28 to 50 |
| Models, vectors, counts and digests: 1 to 2.5 for each | 18 to 45 |
| A fresh reader for each step, and the fixes | 15 to 25 |
| **Whole join** | **60 to 120** |

Fix rounds of the single texts are not in this. In wall-clock time, with four agents in a step, rehearsal, and the models one step behind, I expect 45 to 90 minutes for a step: **14 to 27 hours for one line of 18 merges, 11 to 23 for the longest chain of 15 in the recommended way, after the texts are finished.** That does not fit into what is left of a 24 hour sprint. Two ways to have something whole earlier: join 6, the year change, 7, 8, 9 and 10 first (their fix rounds are small), or join the documents and let the models follow. Do step 7 first and time it; it is the largest of its kind, and this table should then be replaced by its number.

## Not verified

- No conflict was settled for meaning, and no joined text was read as a whole. I read the left pieces of the requirement lines at five steps, not the design documents'.
- Not run on the renumbered branches: `raised`, `misreadings`, `compare`, and the model scripts of 11, 13, 15, 16, 18 to 22 and 24, but for the `lines` and `sections` checks above. No Rust.
- The model of any joined line: none exists.
- Branches 13, 14, 15, 19, 20, 21, 23 and 24 were still moving; five of them changed within the half hour of the trial.
- The byte ranges of `ALLOCATION.md` against the texts.
- The trials ran with `renumber.py` one small repair before its last state (the sections of 15 and 16 and the concern of 17 named above). The `join/*` branches in the clone `trial` are made with the last state.

## Where the trial lies

`/tmp/claude-1000/s/932045526554/scratchpad/join/`: `trial` (branches `join/*`, renumbered, not merged); `line` (`step-6-…` to `step-24-…`, the whole line, **what was left is settled wrongly on purpose**); `two` (both two-track trials); `pairs` (before and after); `reports/` (for each step: `line-N-….merge.md` with every piece as base, line and new; `….check.txt`). A restart of the machine may clear the folder; everything can be made again with the scripts here in about half an hour.

## Decided by the coordinator (30 December, 19:50; Julian has not seen these; they go into the register)

1. **The third way is taken:** one line through 6, the year change, 7, 8, 9 and 10; then 12, 17, 20, 21 beside 11, 13, 14, 15, 16, 18, 19, 22, 23, 24; then one last join, read by a fresh reader who has both families' rulings pages.
2. **Step 7 is done first and timed** (after the year change is on the line), and the estimate table above is replaced by its figure.
3. **The inherited finding of version 7** (start of an approval's term) is repaired on `cc/v7-text` alone; the texts on it get it through the line. Their fix rounds were told so.
4. **HR-Y:** the year change moves to HR-X; payments keeps HR-Y.
5. **Fix rounds were started from the inspectors' pages as they stood at 19:05 to 19:15** for versions 9, 16, 17, 18 and 22 (each page complete but for its Rust run in the machine queue), to save the hours of the queue. If a Rust run then shows something, it goes to the author as a second item.
6. **The whole join does not fit the 24 hours of the sprint.** What is aimed at inside it: every text written, inspected and through its fix round, and the line joined through version 10. The rest of the join is listed for the handoff with this page.
