# Step 20: version 20, limits by entry method

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `77f79990` (step 17) |
| The text's head | `97918035` on `cc/entry-text` |
| Renumbered copy | `b7d52b25` on `cc/line-in-entry-text` |
| **Head after** | **`@@HEAD@@`**, the merge |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle`, and not `BREAKS.md`, differs from `77f79990`. Proof §6.6 is the same byte for byte. Outside the documents only scripts and the vectors under `gym/card-year/third-model` changed.

## Questions left open

In each the reading was taken that changes least. The lines that carry it are named.

| # | Question | Reading taken | Other reading | Price of the one taken | Price of the other |
|---|---|---|---|---|---|
| 1 | **Does a refusal by the limits (11), in time, mark an open block of stand-in?** The network makes the test, the issuer uses the outcome | Yes: the request reached the issuer in time. `STANDIN-124`, stand-in-complete design §5.2, entry design §4, engine §24.2 | No, as for a token that is not good (code 9) | A thief's request over a ceiling can end a block at the next midnight; the next block starts with the smaller sum | `card.network` leaves the block as it is where its own test failed; a line of its own, and VS9 needs the limits |
| 2 | **Does a late yes use points, and does a ceiling hold it?** | Neither. `ENTRY-011`, `-031`; entry design §2.3 | Both, when the answer arrives | With a slow issuer a thief who only types the number gets up to 25,499.90 dollars in a cycle, and the same purchase is refused when the issuer is quick and approved when it is slow. **For the owner:** the other reading, that late approvals count towards the points once the issuer knows of them, is what a specialist would more likely expect | The late answer has to carry the entry mode, or the network a byte; and a yes could be refused after the shop has its answer |
| 3 | **Is a late request beyond the reach of sixteen part of an outage?** | No. It is dropped before anything reads it: no block opens, no refusal, no report. `ENTRY-058`, `-060` | The network answers it with 7 | A shop hears nothing, and the outage's figures do not show it | A log entry for a number that has no place in the log |
| 4 | **Manifest: version 17 and version 20 both put lines "directly after" `standin_day_count`** | The five of version 20 first, then the six of 17. `WORLD-1452`, `-1686` | The six first | `WORLD-1452` had to say "behind those of version 20" | `WORLD-1686` names another line; the order no longer follows "the later version stands nearer" of step 17 |
| 5 | **A charge or an amount for kinds 188 and 189 on a request that is reversed or cleared in parts** | Such requests are no target. World §28.6 | All legs are rewritten in proportion | A few targets less | A rule for dividing an amount over parts |
| 6 | *Decided otherwise since, `12-21-FIXES.md`: they are cases before version 20 is built.* **The eleven examples with reversals and parts** (W01 to W11) | They stay in `entry-limits-waiting-examples.md`; no line and no test cites them. They agree with a model made for this check (149 values) | They become E47 to E57, and the suite has 55 cases | A give-back after a reversal has no case in the suite | Both models of `entry-limits` have to learn version 7 first |

Settled by the texts, and now written out: a refund gives nothing back to a virtual card; a part and a reversal do, as one sum for each step; a leg with a wrong value raises no number and counts as lost; versions 17 and 20 agree when the limits are off or everything is proven.

## What the fresh reader should look at first

1. **Questions 1 and 2.** No example has one of the two meetings.
2. **`ENTRY-029` and `-030`** beside `LIFE-060` to `-069`: that a part, the release by a final part, a reversal and an expiry in one step give one sum.
3. **`number_use_permille` of `limited`: 900 → 700** (`WORLD-1677`). With the final rule of version 10 a leg with a wrong value is a dead letter and no longer uses a request, so other requests are approved, and three rows of the entry floor were empty in the model. 700 fills all of them again; only one request uses points and then gets code 2. The model has no late answers. The oracle has the last word.
4. **The table of counterparts** at the end of `entry-limits-specs.md` (21 rows) and the nine in the engine leaf: is one missing?
5. **`STANDIN-122`**: a block opens also for an approval beyond the log. It named a line that ends at 19.

## Numbers moved

ENGINE-OPS 140–150 → 421–431, TICK 49 → 271, SETTLE 95–98 → 301–304, RUN 245–249 → 491–495, WORLD 645–679 → 1671–1705, PROOF 1480–1527 → 2391–2438, RULES-ENTRY 1–64 unchanged. Mutation kinds 85–90 → 188–193 (174 to 187 name no kind yet; 130 in all), draw concerns 22–23 → 40–41. Engine section 24, world section 28, proof section 30. The collision of `WORLD-645` and `-646` with the tokens text is gone with it: every id stands once.

4,237 requirement lines before, 4,405 after: 168 of version 20. None of either text is missing but the 28 that the final versions 10 and 12 had deleted (`FRONT-023` and others). No marker changed.

## Written on older versions 10 and 12

The line's versions win. Where the text still had "refused for its presentation" with code 8: the word is gone from the limits, `ENTRY-013`, `-015`, `-018`, `-020`, `-027`, `-058` and `ENGINE-OPS-430` say "claimed" or "proven" only; the row is gone from design §2.3 and §4 (four tests of the issuer stand before the limits, not five); examples E07, E13, E36 and E40 show dead letters; one mutant is gone (70 are left).

`PROOF-2393`'s list of flags and the paragraph of proof §2 lacked version 17 since step 17. Both have 17 and 20 now. The world design still said "all for 12" of the mutation kinds; it now says 114 for 12, 124 for 17, 130 for 20.

## The old lines against version 20

**By script** (`checks/old_lines_v20.py`, with `checks/j20.py` and `checks/w20.py`): 106 predicates from the words of older lines, tested at every record, TICK and checkpoint of 54 examples: E01 to E46 without E13, E34 and E35, and W01 to W11. 402,823 tests. **No line that is open at version 20 is broken.** Of 16 controls, lines that end below 20 or below 17, 14 are broken; the examples do not break the other two (`STANDIN-068`, `-074`, which end at 16).

- The model is the author's, with the rules of versions 7 and 17 put under it for this check. It agrees with all values of the examples; E12 names the low five bits of byte 38, the model returns the whole byte.
- Lines of versions 8 and 9 are tested only where they speak of bytes that must not change.
- No example reaches the second day of a block. Lines that compare two runs, and those of the world and proof leaves, I read.
- One predicate was first wrong and not the text: `AUTH-042`, which ends at 6.

## Lines ended twice

None of the lines ended here had an end already. Twenty-one lines of the rules leaf and nine of the engine leaf end at 19 now; seven of the first and five of the second are of version 17, which the author did not have.

## Pieces settled by hand

163 conflicts: `merge_help.py` settled 105; the other 58 I settled by hand, without a helper: the lists of versions, §§ of the world and proof design where both add a part at the same place, the tables of `rules-design.md`, and the scripts.

## Sentences changed for meaning

@@MEAN@@: @@OWN@@ lines of version 20, @@OLD@@ lines of the line, and @@DES@@ sentences of design documents, decisions and examples. Annexes 1 and 2 have each with its old and new words. In @@LISTS@@ more lines 20 was added to a list or a range alone.

## Checks

| Check | Result |
|---|---|
| `joined_check.py --landed 1,…,12,17,20 --read` | no errors; 50 lists and 7 sentences to read, all right as they stand |
| `entry_docs.py lines`, `facts`, `planted`, `mutants` | ok; 4,405 lines, 30 end at 19; 433 places, 961 numbers and names; every planted change noticed; 70 of 70 rows |
| `entry_check.py examples`, `raised`, `planted`, `vectors` | 46 of 46 in both models, 1,664 values; 446 rows and 580 numbers changed, all noticed; 9 of 9 images; 100 vectors, 0 differences |
| `entry_check.py compare 60` | 60 streams, 0 differences, 0 violations |
| `entry_waiting.py` | 11 examples, 149 values, 0 differ |
| `entry_world.py` | floor, manifest lines, W28, W31 and the kinds 188 to 193 as the documents say; the model's stream has 4,203 records, 1,656 requests, 218 with code 11 |
| `complete_docs.py`, `complete_check.py` | ok; 100 vectors, 0 differences |
| `tokens_docs.py`, `tokens_check.py`, `tokens_world.py` | ok; 40 of 40, 1,093 values |
| `front_docs.py`, `front_check.py examples` | ok; 35 of 35, 1,105 values |
| `standin_docs.py`, `standin_check.py examples` | ok; 72 of 72, 2,006 values |
| `change_docs.py`, `refunds_prose.py`, `parts_prose.py`, `interest_prose.py` | ok |
| Rust, `proof-core` and `proof-errors` | @@RUST@@ |

## Not verified

- **No model of the tree has version 20 on versions 7 to 9 and 17.** The author's two stand on version 12. The joined scratch model has 7, 10, 12 and 17 and neither interest nor refunds; that these meet nothing here is by reading.
- **`vectors.json` cannot be given to a program that holds the whole line.** Found at step 21: on the scratch model 68 of its 99 streams of version 20 end otherwise, and 5 have parameters that version 17 refuses. `PROOF-2415` demands the file of the pipeline; it has to be made again with the joined model first. Since step 21 the file says so.
- The questions 1 to 3 have no example.
- The counts of `limited` come from the generator of version 12: no late answer, no report of a refusal, no part, no reversal.
- `entry_check.py compare` ran over 60 streams, not the 1,000 of the author; `misreadings 40` ran to its end after the join, but only its last lines were kept, so its count is not reported here.
- The 105 pieces that the script settled were checked by the scans and the document scripts; I did not read each again.

## Changes to scripts

- `entry_invariants.py`: keeps who was answered in time itself; the front's judge no longer does.
- `entry_examples.py`, `entry_check.py`, `entry_world.py`, `entry_docs.py`: dead letters, numbers of the kinds, the value 700, patterns of the joined text. `vectors.json` was written again by both models, which agree.
- `complete_docs.py`, `tokens_docs.py`, `front_docs.py`, `change_docs.py`: versions, counts, "17 to 19".

## Clock

Start 14:05:27, merge committed @@END@@. No suspend in between. No helper.
