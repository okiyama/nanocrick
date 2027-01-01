# Step 8: version 8, interest at a daily rate

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `adcabfd2` (step 7) |
| The text's head | `01e71e5e` on `cc/v8-text`; still its head at 21:07 |
| Renumbered copy | `a373b678` on `cc/line-in-v8-text` |
| **Head after** | **`2734a70b`** |

No file under `crates/`, `conformance/`, `gym/card-year/src` or `gym/card-year/tests` differs from `adcabfd2`. A Rust test reads two documents: `BREAKS.md`, not touched, and the table of proof §6.6, the same byte for byte. The lines with "scale `release`" of the world specs are the same too.

## What the fresh reader should look at first

1. **Interest on what the network approved.** The rules cover it (annex, *Interest beside a stand-in approval*). No example, no generated stream and no model has it. Two examples are named there that would show it.
2. `STANDIN-026`, `-072` say "6 or higher" with a clause that sends the reader to `INTEREST-013`, `-039` from 8 on. All other lines that change at 8 end at 7.
3. The row of `interest` in the table of proof §11.4. No text had one, so four allocation cases had no demand on the kinds of step they must meet. I gave it that of `parts`. Not measured.
4. Payload byte 2 of an opening: engine design §12.3 had no reader for the rate and still called the two bytes reserved. I added `AccountOpenPayload::rate()` and the paragraph *Payload*.
5. `WORLD-257` against `-702`: what a `full` payer pays. 257 speaks for `full` up to 7 only.

## Numbers moved

765 places. ENGINE-OPS 90–96 → 131–137, TICK 44–52 → 71–79, SETTLE 95–97 → 131–133, RUN 236–239 → 291–294, WORLD 554–603 → 691–740, PROOF 1374–1426 → 1531–1583, RULES-INTEREST 1–82 unchanged. Mutation kinds 69–72 → 80–83, draw concerns 17–18 → 19–20, W23 → W25. Engine section 12, world section 16, proof section 18, proof specs section 13.

Requirement lines: 3,165 before, 3,373 after (208 of version 8, none written at the join). None is missing, no marker changed.

## Lines ended twice

Four are in play: `LIMIT-012`, `-042`, `-048` and `ENGINE-TICK-036`. Each keeps the earlier end, at 5. For 8 speak `INTEREST-013` with `STANDIN-026`, `INTEREST-039` with `STANDIN-072`, `INTEREST-077` with `LIFE-113`, and `TICK-072`.

## Pieces settled by hand

29 were left by the script and 133 were to be read, of 129 conflicts. Rules 9 and world and proof 15 are in the annexes. The other five, in `engine/`, I settled: the line's text stands, with 8 added.

**Changes to scripts of the texts** (`gym/card-year/third-model/`): `standin_docs.py`, four patterns that knew no version above 7; `interest_prose.py`, the numbers of two draw concerns; `interest_check.py` and `vectors.json`, one sentence that these vectors have nothing of stand-in; `interest_a.py`, the same in its first paragraph.

## Sentences changed for meaning

About 170: 32 in `rules/`, 125 in `world/` and `proof/`, 15 in `engine/` and `decisions/`. The first two groups have old, new and why in the annexes. Mine:

| Place | Old → new | Why |
|---|---|---|
| `ENGINE-TICK-039`, `-043` | "6 or higher" → "6 or 7" | `TICK-071`, `-072` speak for 8 |
| `ENGINE-TICK-071` | adds `stand-in-design.md` §6 | version 8 has the network's counters to reset |
| `ENGINE-TICK-072` | compared with `TICK-024` and bytes 42 to 43 → with `TICK-043` | the same |
| `ENGINE-RUN-292` | reserved `32..40` → `39..40` of AUTH | stand-in has 32 to 38 |
| `ENGINE-RUN-274`, `-277` | versions 1 to 7 → 1 to 8; kind 8 "at 7" → "at 7 and 8" | 8 is on the line |
| Engine design, table of versions, *Views*, *Kinds*, §12 | a column for 8; the payload of an opening depends on the version; the masks are those of 7 | the same |
| Engine design §12.3 | new reader and paragraph, see above | was missing in the text |
| Proof §11.4 and §18.7 | the row of `interest`, see above | was missing in both texts |
| `decisions/year-change.md`, `approval-life.md` | version 8 named where only 7 was | the same |

## Checks

| Check | Result |
|---|---|
| `joined_check.py --landed 1,…,8 --read` | no errors; 25 lists and 7 sentences read, none wrong |
@@CHECKS@@
| Rust, `proof-core` and `proof-errors` | run on `2734a70b` on 31 December from 11:57 to 12:00, after the suspend: 234 passed; 74 passed, 2 ignored. Log: `/home/julian/Projects/nanocrick-line/target/line-yc.txt` |

## Not verified

- **No joined model has interest.** The digests of `interest` and of its mutated stream (`WORLD-707`, `-708`), the claim that the other 74 kinds have a target there, the floor of `PROOF-1543`, and the effect of parts before an advice on a balance of a day wait for the model lane, one step behind.
- The vectors of `interest/` have `AUTH.network_next` at 0, where a table of version 8 counts it up. The file says so. A Rust oracle must not be tested with them before they are written again.
- `interest_check.py compare` and the full `misreadings`, `interest_world.py`: not run. The models did not change but for one comment.
- I read the list for `rules/` in full, and that for `world/` and `proof/` but for the lines marked "as joined".

## Forks taken

| Fork | Taken | Other answer |
|---|---|---|
| Set `interest` | no late answers, as in `parts` | the defaults of stand-in; then the network's approvals bear interest there, and the floors have to be found again |
| `STANDIN-026`, `-072` | "6 or higher" with a clause for 8 | end at 7; nearer to one speaker for each version, and `standin_docs.py` has to learn the form |
| S44 and X4, the refused version | 9 | leave the row out |
| `WORLD-594`, `-694`, lowering the version | 594 from 7, 694 from 8 | one line for both |
| `WORLD-637`, bytes that are zero | at 7 and 8, naming the rate | 637 at 7, `-727` for all of it at 8 |
| Proof §11.4, `interest` | both kinds of step required | nothing required |

## Errors found and left

Seven, in part 9 of the second annex. None is of this step.

## Clock

Start 20:47:23. Merge commit 21:07, after 20 minutes. @@END@@ The machine stood at a load of about 60. No suspend fell into it.

| Part | Minutes | |
|---|---|---|
| Script | under 2 | renumbering, merge, sorting |
| Hand pieces and reading | about 15 | two helpers side by side for 9 and 11 minutes, and I beside them for `engine/` |
| Document checks | about 4 | `standin_docs.py`, `interest_prose.py` |
| Models | @@MODELS@@ | after the commit, one process |
| Rust | 3 | after 16 hours in the queue, a suspend among them |

The commit times and those of the helpers are from logs, the others are estimates. My estimate for the commit was 15 to 20 minutes.
