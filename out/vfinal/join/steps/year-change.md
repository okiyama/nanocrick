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

"First tree" is `2211c6ee` with the repair of the two checks, before the last commit of the text. That commit changes no rule of the models and no stream.

@@CHECKS@@

**Rust:** `proof-core` and `proof-errors` are built, and the run has waited for the machine lock since 19:44. @@RUST@@ The log is `/home/julian/Projects/nanocrick-line/target/line-yc.txt`; it records the commit at which the run starts.

## Not verified

- No Rust test has run on the line.
- The streams ran at about a tenth of the author's counts.
- I read the places where the two sides meet, and the text's last commit. I did not read the whole year-change text again; its two inspections did.

## What a fresh reader should look at first

1. `PROOF-1341` to `-1346` in `proof-specs.md` together with the paragraph on successor manifests at the head of that file. `-1342`, `-1343` and `-1346` do not name the image of `E` as an exception. They rely on that paragraph, which has that image judged by the older version.
2. Rows R4 and R6 of proof §13, where both sides wrote.
3. `KEPT` in the two scripts, against the block ends in `ID-PLAN.md`.

## Clock

@@CLOCK@@

## What the step taught

- **A commit that comes after its branch has landed** needed one more thing from `renumber.py`: `apply --landed OLDHEAD` makes the copy that has landed an ancestor of the new one. Before, that happened only for commits on which another branch stands.
- **Every text's own document check has the "above the range" test**, or may have it. Give it a `KEPT` line when its branch lands. This is a fixed small piece of each step.
- **The document checks of the texts are the slow part**, not the merge.
- **The same outdated sentence comes with nearly every later step:** "the one change of version inside a run is that from 4 to 5". The work list, by file and branch, is the table in `out/year-change/text/FOR-INSPECTOR.md` (item S3 there). At step 7 it is `approval-parts-design.md`.
- **Step 7, rehearsed** on `cc/v7-text` at `de7851bc` against the line at `2211c6ee`: 137 conflicts, 51 pieces left for a hand, 117 to read, and 3 places to read from the renumbering.
