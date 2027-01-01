# Step 10: version 10, how a card was presented

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `53c60534` (step 9) |
| The text's head | `7d730d73` on `cc/fop-text` |
| Renumbered copy | `0c00c76a` on `cc/line-in-fop-text` |
| **Head after** | **`861e6f14`**: the merge `767aeca1` and one sentence that stood twice |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle` differs from `53c60534`. Proof §6.6 is the same byte for byte.

## What the fresh reader should look at first

1. **`FRONT-004`**, version 10 beside version 5. Its list of conditions is now long: no answer time, no kind 7, 8 or 11, no part byte, no rate, `F` = 0, `N` at most 2,047. Is the claim still worth its length?
2. **The set `presented`** (`WORLD-859`, world §18.2). It has the settings of versions 7 to 9 at values with which nothing of them happens. The floors were counted with models that stand on version 6. No run says yet that the stream is the same on version 9.
3. **The kinds in `hostile-presented`** (`PROOF-1690`, `WORLD-874`): 1 to 64 and 95 to 105. It no longer says "every kind of version 10", since 21 kinds have no target in `presented`. The nine of 65 to 82 that have one are left out as well; see the forks.
4. **`WORLD-892`** has a new content. W14 does not exist from version 7 on, so the line now says that W21, W23 and W24 do not look at a presentation.
5. **W28** also asks that no reversal stands behind a refused request. A refund there breaks W27 already.
6. `ENGINE-OPS-152` is the line that ends at 9 in the table of engine specs, in place of `OPS-096`, which ended at 6 already.

**Dead letters and code 8.** No version 9 line says anything of a leg that fails the keyed check or of response code 8 (searched in all specs and designs). There was nothing to bring into agreement. Version 10's rule stands alone: such a leg is dead-lettered with reason 11 by `card.edge` before any account state is touched, and code 8 is free (`PROOF-1684`).

## Numbers moved

ENGINE-OPS 100–122 → 161–183, TICK 46 → 101, SETTLE 93 → 161, RUN 235–239 → 321–325, WORLD 536–601 → 851–916, PROOF 1376–1433 → 1681–1738, RULES-FRONT 1–55 unchanged. Mutation kinds 65–75 → 95–105, draw concerns 17–19 → 22–24, W22 → W28. Engine section 14, world section 18, proof section 20. The OPS numbers that version 10 does not use are now 168 to 172 and 175; the sentence in engine specs still had the old ones and is corrected.

3,627 requirement lines before, 3,812 after. None of either text is missing, no marker `[x]` or `[ ]` changed, none is new.

**The draws follow the concern numbers.** The new numbers 22 to 24 make `presented` another stream: 4,229 records, 1,500 requests, 224 forged, 165 refused, 330 dead letters (before: 4,236, 1,497, 225, 168, 336). World §18.2 has the new figures. Every situation of the presentation floor occurs in it.

## Lines ended twice

`ENGINE-OPS-096`, `RULES-STANDIN-057`, `-086` and `RULES-INV-013`. Version 10 ended them at 9; the line had ended each earlier. Each keeps the earlier end. That makes 12 on the line with the eight of step 9.

## Pieces settled by hand

135 conflicts; 37 were left by the script and 124 were to be read. All were settled by me, without a helper. In `engine/`, `world/` and `proof/` the line's side stands with version 10's part added. In `rules/` some needed a text of their own: byte 1 of an approval, the rows of the layouts, V13.

## Decisions taken

1. Version 10 is version 9 plus presentations; `FRONT-003` compares with 9.
2. Only the two authorization legs carry a presentation.
3. Layouts are those of 9 with approval byte 1 and payload bytes 20, 21 and 24 to 31.
4. Record kinds 1 to 8 and 11; 105 mutation kinds.
5. Manifest: the 57 lines of versions 2 to 9, then ten settings behind `refund_days_max` and three counts behind `refunds_beyond_range`; 117 lines in all.
6. The refused version in the examples is now 11.
7. No year changes to or from 10.

## Sentences changed for meaning

@@MEAN@@: @@OWN@@ lines of version 10, @@OLD@@ lines of the line, and @@DES@@ sentences of design documents, decisions and examples. Annexes 1 and 2 have each with its old and new words. In @@LISTS@@ more lines 10 was added to a list or a range alone.

## Items 1 and 2 of the reader of step 7

Still open, for the model task after this step: a set of streams with network approvals cleared in parts or taken back, and P24 and B19 on joined models. The drafts and models stand in `/home/julian/Projects/nanocrick-notes/out/vfinal/join/model-task/`.

## Checks

| Check | Result |
|---|---|
| `joined_check.py --landed 1,…,10 --read` | no errors; 34 lists and 7 sentences read, all right as they stand. One wrong list was found by it: world §7.1 said that version 5 has kind 10 |
| `front_docs.py lines`, `facts`, `planted` | ok; 509 places, 1,099 numbers and names |
| `front_check.py examples`, `vectors`, `planted`, `hash` | 35 of 35 in both models, 1,105 values; 60 values and 40 vectors, 0 differences; ok; ok |
| `front_world.py` | the floor, the manifest lines, W28, the kinds 95 to 105: as the documents say |
| `standin_docs.py lines`, `facts`; `change_docs.py lines`, `facts` | ok |
| `refunds_prose.py`, `parts_prose.py`, `interest_prose.py` | right; every raised number is noticed (392, 693, 441) |
| `refunds_check.py examples`, `vectors`, `planted`; `refunds_interest.py` | 67 of 67, 2,639 values; 130 vectors, 0 differences; ok; right |
| `interest_check.py examples`; `parts_check.py examples`, `vectors` | 69 of 69, 2,391 values; 47 of 47 but for P24 and B19, which need stand-in; 170 vectors, 0 differences |
| `refunds_check.py raised`, `standin_docs.py planted` | 1,994 numbers raised, 0 not noticed; ok |
| Rust, `proof-core` and `proof-errors` | queued 12:36:52, takes the tree as it stands when the lock is free (`861e6f14`), one run for steps 9 and 10, behind the machine lock; log `/home/julian/Projects/nanocrick-line/target/line-v10.txt` |

## Not verified

- **No model has version 10 on version 9.** The models of `front-of-path/` stand on version 6 and refuse 7 to 9. So `FRONT-003` is shown for 10 beside 6 and not for 10 beside 9. For `FRONT-004` the script `front_check.py compare` plays versions 5 and 10; it was not run here, and its streams have no part, rate or refund.
- The table that says what a clearing, reversal, advice or refund does when it names a refused request is by reading.
- The digests of `presented` and `hostile-presented` wait for the generator in Rust. A Rust oracle must not be tested with `vectors.json` as if it held versions 7 to 9; the file says so.
- `front_check.py compare`, `misreadings` and `raised` were not run after the join. The models themselves did not change.
- What versions 7 to 9 and a presentation do together is in no example and in no named stream. World §18.2 and proof §20.5 say so.

## Forks taken

| Fork | Taken | Other answer |
|---|---|---|
| Kinds in `hostile-presented` | 1 to 64 and 95 to 105, the course on which its floor was found | also 65 to 68, 70, 71 and 80 to 82, which have targets there; 80 and 81 close an account for the whole stream |
| `F` in `presented` | 0 | the default of version 9; then the table has slots that nothing uses |
| F29, a presentation below version 10 | stays at version 6 | version 9; both are "below 10" |
| `presentations` in the output of `run` | directly after `advices` | at the end, after `refunds` |

## Changes to scripts

`front_docs.py`: numbers and patterns for the joined text; two facts more. `front_world.py`: places of the manifest lines, reversals in W28, six kind numbers that the renumbering had missed. `front_a.py`, `front_world.py` and `vectors.json` say in words that nothing of versions 7 to 9 is in them. `standin_docs.py`: 52 allocation cases; `STANDIN-011` and `-012` end at 9.

## Clock

Start 12:16:24, commit 12:36:52, the last sentence and the page 12:40. No suspend in between. No helper.
