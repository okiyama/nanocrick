# Step "year change": a year that changes from version 4 to 5, or from 5 to 6

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `0228d4dd` (step 6) |
| Merge of the text at `14d2f2ed` | `2211c6ee` |
| Repair of two document checks | `b91d6551` |
| Merge of the text's last commit, `79daa218` | `d176f22a` |
| **Head after** | **`d176f22a`** |

The renumbered copy is `cc/line-in-year-change-text`, `7e2110cd` and then `de28a4d6`. No file under `crates/`, `conformance/`, `gym/card-year/src` or `gym/card-year/tests` differs from `0228d4dd`.

## Numbers moved

| Namespace | On the author's branch | On the line | Kept for it up to |
|---|---|---|---|
| `ENGINE-TICK` | 46–50 | 51–55 | 60 |
| `ENGINE-RUN` | 235–253 | 240–258 | 270 |
| `WORLD` | 539–556 | 554–571 | 590 |
| `PROOF` | 1378–1430 | 1393–1445 | 1450 |
| `RULES-SWITCH` | 54–93 | the same | 110 |

336 places changed, none left to read. The script's own check: digits alone changed, no number is defined twice, and every citation resolves as before. Five `PROOF` numbers are left in the block.

## Pieces settled by hand

One, in the second merge: `change_docs.py`, where the author's new end of the `PROOF` range met the line `KEPT` that I had added below it. Both are kept.

The first merge had one conflict, three neighbouring lines of `proof-specs.md`: `PROOF-1344` and `-1345` changed by the year change, `PROOF-1346` by `0228d4dd`. Each line was changed by one side only, so `merge_help.py` settled it.

## Sentences changed for meaning

None in the documents. I read the changes of `0228d4dd` (VS6 needs the egress file; row R6 of proof §13) against the year change. They agree: the second directory holds the outputs of the whole stream, so VS6 has its egress file there.

Changed in the checks, because each took every later text's number for a mistake:

| File | Before | Now |
|---|---|---|
| `third-model/stand-in/standin_docs.py`, `lines` | complains of every number above version 6's last | complains of a number between version 6's last and the end of its block (`KEPT`) |
| `third-model/year-change/change_docs.py`, `lines` | the same for the year change | the same repair |

## Lists of versions, and lines ended twice

`joined_check.py --landed 1,2,3,4,5,6 --read`: 0 errors. It names 19 lists that seem to skip a version and 7 sentences that seem to deny one. I looked at all 26: the lists are counts, times, response codes and epochs, and the sentences are true. Nothing was changed.

Of the 72 old lines that two or more texts end, none is in play here. The first five come with version 7.

## Checks

Both models of each text, their streams, checks and vectors are byte for byte the authors' files. "First" is the tree before the text's last commit, "final" is `d176f22a`. That commit touches neither a model of the rules nor a stream.

| Script | Command | Tree | Result |
|---|---|---|---|
| `change_check.py` | `examples` | final | 33 of 33 in both models, 1,161 values |
| | `raised` | final | 409 numbers, 0 not noticed |
| | `every 20` | final | ran to its end: a program that loses the number shows it, one that loses nothing does not |
| | `tables` | first | 2 of 2 reported by the invariant expected |
| | `vectors` | first | 80, 0 differences |
| | `compare 100` | first | 0 differences, 0 violations, 6,602 restarts |
| | `misreadings 12` | both, see below | **exit 1**: 45 of 52 |
| | `misreadings 1` | final | each of the 52 breaks an example; run for that alone |
| `change_docs.py` | `lines` | final | 2,912 lines, 135 of the year change, no complaint |
| | `bounded 0228d4dd` | final | 2,777 old lines, 45 with other words, as listed |
| | `facts`, `planted` | final | 321 at 131 places; 0 not noticed |
| `change_world.py` | | final | ran to its end, exit 0 |
| `standin_check.py` | `examples` | first | 72 of 72 in both models, 2,006 values |
| | `raised`, `vectors` | first | 765, 0 not noticed; 100, 0 differences |
| | `planted` | first | exit 0 |
| | `compare 100` | first | 0 differences, 0 violations |
| | `misreadings 20` | first | **exit 1**: 48 of 56 |
| `standin_docs.py` | `lines`, `facts` | final | 264 lines of version 6, no complaint; 1,139 at 428 places |
| | `planted` | after 19:46, final | 0 not noticed |
| `standin_world.py` | | final | exit 0; `standin` has the sha256 on the author's page, `8f1fdab0…9215b` |

**The two that end with 1.** These commands also ask that a stream shows each misreading, and at a tenth of the streams some do not: 7 of 52 and 8 of 56. Every one of them breaks an example. The authors report 52 of 52 and 56 of 56 at their full counts, with the same files. I did not repeat the full counts. So at a tenth of the count this command cannot pass, and its exit code says nothing about the merge.

**A mistake of mine:** I merged the text's last commit while `change_check.py misreadings 12` was running. It read the new example J30 with the old code, so it counts J30 against 44 of the 52. That is why I ran `misreadings 1` on the final tree.

**Rust:** `proof-core` and `proof-errors` are built, and the run has waited for the machine lock since 19:44. At 20:03 it had not started. The log is `/home/julian/Projects/nanocrick-line/target/line-yc.txt`; it records the commit at which the run starts.

## Not verified

- No Rust test has run on the line.
- The streams ran at about a tenth of the author's counts.
- I read the places where the two sides meet, and the text's last commit. I did not read the whole year-change text again; its two inspections did.

## What a fresh reader should look at first

1. `PROOF-1341` to `-1346` in `proof-specs.md` together with the paragraph on successor manifests at the head of that file. `-1342`, `-1343` and `-1346` do not name the image of `E` as an exception. They rely on that paragraph, which has that image judged by the older version.
2. Rows R4 and R6 of proof §13, where both sides wrote.
3. `KEPT` in the two scripts, against the block ends in `ID-PLAN.md`.

## Clock

From 19:40 to 20:04, 24 minutes, on a machine at a load of about 50.

| Part | Minutes | |
|---|---|---|
| Script | under 2 | the merge commit stood 45 seconds after the start; the second renumbering took 4 seconds |
| Hand pieces | about 3 | one conflict, two repairs of checks, `--landed` in `renumber.py` |
| Reading | about 5 | the two sides where they meet, 26 places of `joined_check.py`, the last commit |
| Models | 20 | 19:41 to 20:01 with three processes, 54 minutes of process time; the two `misreadings` commands took 21 of them |
| Waiting | 11 | the part of the models during which I had nothing else to do for this step |
| Rust | open | built in 3.5 minutes; in the queue since 19:44 |

The hand pieces and the reading are estimates from the times of the commits; the rest is from logs. They ran beside the models, and so did the page for step 7's ruling, so the rows do not add up to 24. The first plan refresh and renumbering, before 19:40, are not in it. This step had 1 conflict where step 7 has 137: **its time does not stand for the later steps.**

## What the step taught

- **A commit that comes after its branch has landed** needed one more thing from `renumber.py`: `apply --landed OLDHEAD` makes the copy that has landed an ancestor of the new one. Before, that happened only for commits on which another branch stands.
- **Every text's own document check has the "above the range" test**, or may have it. Give it a `KEPT` line when its branch lands. This is a fixed small piece of each step.
- **The document checks of the texts are the slow part**, not the merge.
- **The same outdated sentence comes with nearly every later step:** "the one change of version inside a run is that from 4 to 5". The work list, by file and branch, is the table in `out/year-change/text/FOR-INSPECTOR.md` (item S3 there). At step 7 it is `approval-parts-design.md`.
- **Step 7, rehearsed** on `cc/v7-text` at `de7851bc` against the line at `2211c6ee`: 137 conflicts, 51 pieces left for a hand, 117 to read, and 3 places to read from the renumbering.
