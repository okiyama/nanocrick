# Step 12: version 12, tokens and virtual card numbers

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `82d410ed` (the fixes to steps 8 to 10) |
| The text's head | `e80b6235` on `cc/v12-text` |
| Renumbered copy | `fb7ae964` on `cc/line-in-v12-text` |
| **Head after** | **`ca2f423e`**, the merge |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle`, and not `BREAKS.md`, differs from `82d410ed`. Proof §6.6 is the same byte for byte. Outside the documents only scripts under `gym/card-year/third-model` changed.

## What the fresh reader should look at first

1. **REFUND slots and the settlement step at version 12.** `TOKEN-059`, `-062` and `-073` now stand on versions 7 to 10. The tokens models have no refund, reversal, part or interest, so this is by reading alone.
2. **Which lines end below 12.** `INTEREST-013`, `REFUND-017`, `-054`, `-065`, `ENGINE-TICK-091`, `-092` and `WORLD-805` to `-808`, `-835`, `-836` were ended by me. The author of the text could not know them. Is one missing?
3. **`WORLD-999`**: the manifest line `records_credential` stands directly after `records_refund`.
4. **`PROOF-1644`**: V13 is taken out of "9 or higher" and said for version 9 alone, because `PROOF-1722` and `-1847` give it other forms at 10 and at 12.
5. **What a clearing, a reversal, an advice or a refund carries.** The joined text says: no number, and none gives anything back to a virtual card (engine §16.4, world §20). That follows from version 12's text, which knows no refund.

## The author's script `onto.py`

Judged on a scratch copy. It misses nothing. Its result is that of a plain merge of the text into version 10, but for four conflicts, whose answers are right, and the changes that its author announces: the lines `STANDIN-028`, `-031`, `-033`, `-039`, `-044`, `-046`, `-063` and `-077` and `OPS-081`, `-082`, `-089` and `-090` end at 11, `OPS-113` as well, each with a counterpart; one row for a mutant; some patterns in `front_docs.py`. I took that tree as the first of two stages, renumbered it, and merged it into the line by hand. Version 10's final rule on a refused leg stands everywhere.

## Numbers moved

ENGINE-OPS 123–139 → 211–227, TICK 47–48 → 131–132, SETTLE 94 → 181, RUN 240–244 → 351–355, WORLD 602–646 → 981–1025, PROOF 1434–1479 → 1811–1856, RULES-TOKEN 1–80 unchanged with the gaps 36, 39, 74 and 75. Mutation kinds 76–84 → 116–124 (106 to 115 name no kind yet; 114 in all), draw concerns 20, 21 → 28, 29, W23 → W31, mutant rank 8 → 10. Engine section 16, world section 20, proof section 22.

3,813 requirement lines before, 4,005 after: 192 of version 12. None of either text is missing, no marker `[x]` or `[ ]` changed, none is new.

**The draws follow the concern numbers.** `credentialed` is therefore another stream than in the text alone: 3,875 records, 1,480 requests, 993 of them with a number, 46 numbers issued and 7 ended. World §20.2 has the new figures. Every situation of its floor occurs, one of them (approved with a virtual card of kind 7) only once.

## The old lines against version 12

**By script** (`checks/old_lines_v12.py`): 74 predicates, written from the words of about 125 older lines that hold open at version 12, were tested at every record, TICK and checkpoint of the 40 worked examples. That is 195,702 tests on the right tables. **No line that is open at version 12 is broken.** To show that the check can find something, eight lines that end below 12 were held against the same tables: `WIRE-074`, `STANDIN-026`, `-029`, `-031`, `-033`, `-039`, `-072` and `INTEREST-013`. Every one is broken, by 2 to 38 examples.

Its limits:

- T38 runs at version 10 and T39 has only parameters, so neither tests anything here.
- Eleven predicates had fewer than 5 cases, among them a request number that is already taken, a request beyond the decision log, a clearing, and a clean barrier.
- The models know nothing of versions 7 to 9. Lines on parts, reversals, interest and refunds could only be read.
- Lines that compare two runs, and lines of the world and proof leaves, are not in it.

**By eye:** of the 583 unread lines, 499 have the words that the author had, 27 differ in a list of versions, 40 in words and 17 through the final version 10. I read the 84 that differ. No open one contradicts version 12. I also read the open lines of versions 7 to 10; that is where the ended lines in point 2 above, and `PROOF-1644`, came from.

## Lines ended twice

`ENGINE-TICK-039`, `-043`, `-045` and `RULES-STANDIN-018`. The line had ended each earlier and keeps the earlier end. That makes 16 on the line.

## Pieces settled by hand

130 conflicts: `merge_help.py` settled 85 and left 45, which I settled by hand, without a helper. In the engine, world and proof documents the line's side stands with version 12's part added.

## Decisions taken

1. Version 12 is version 10 plus numbers. Version 11 is not on the line and stays free; the lists say so by leaving it out.
2. Lines that end because of version 12 end at 11, or at "9 or 10" in the world leaf, where version 11 has no table yet.
3. Record kinds 1 to 8, 11 and 12.
4. `REFUND` slots, parts, reversals and interest hold at 12 as at 10; `F` is 1 in the version 12 cases.
5. No year changes to or from 12.
6. No named set has a number beside a part, a reversal, a refund or interest. Two rows under "Not attacked" in proof §22.5 say it.

## Sentences changed for meaning

@@MEAN@@: @@OWN@@ lines of version 12, @@OLD@@ lines of the line, and @@DES@@ sentences of design documents, decisions and examples. Annexes 1 and 2 have each with its old and new words. In @@LISTS@@ more lines 12 was added to a list or a range alone.

## Checks

| Check | Result |
|---|---|
| `joined_check.py --landed 1,…,10,12 --read` | no errors; 41 lists and 7 sentences read, all right as they stand |
| `tokens_docs.py lines`, `facts`, `planted` | ok; 4,005 lines; 69 of 69 changed facts noticed |
| `tokens_check.py examples`, `vectors`, `planted`, `singles` | 40 of 40 in both models, 1,093 values; 40 vectors, 0 differences; ok; ok |
| `tokens_world.py` | the floor, the manifest lines, W28, W31, the kinds 116 to 124: as the documents say. Without credentials the stream is that of version 10 |
| `front_docs.py`, `front_check.py examples` | ok; 35 of 35, 1,105 values |
| `standin_docs.py`, `change_docs.py`, `refunds_prose.py`, `parts_prose.py`, `interest_prose.py` | ok |
| Rust, `proof-core` and `proof-errors` | not run yet. The run queued for step 10 still waits for the machine lock and takes the tree as it stands when the lock is free, so it tests `ca2f423e` and covers steps 9, 10 and 12. No second one was queued. Log `/home/julian/Projects/nanocrick-line/target/line-v10.txt` |

## Not verified

- **No model has version 12 on versions 7 to 9.** What a number does beside a refund, a reversal, a part or interest is by reading, and stands in no example and no named stream.
- The digests of `credentialed` wait for the generator in Rust.
- `tokens_check.py misreadings` and `raised` were not run after the join. The models did not change.
- The 85 pieces that the script settled were checked by the scans and the document scripts; I did not read each again.

## Changes to scripts

`tokens_world.py`: `records_refund` in the manifest, and words that say it has nothing of versions 7 to 9. `tokens_docs.py`: the joined numbers, the ended lines, the list of versions. `front_docs.py`, `standin_docs.py`: patterns, versions and counts for the joined text.

## Clock

Start 12:51:30 for both parts, merge committed 13:15:49. No suspend in between. No helper.
