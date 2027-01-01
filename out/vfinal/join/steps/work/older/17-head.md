# Step 17: version 17, stand-in completed

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `ca2f423e` (step 12) |
| The text's head | `16ac06d9` on `cc/standin2-text` |
| Renumbered copy | `1e93a334` on `cc/line-in-standin2-text` |
| **Head after** | **`77f79990`**, the merge |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle`, and not `BREAKS.md`, differs from `ca2f423e`. Proof §6.6 is the same byte for byte. Outside the documents only scripts under `gym/card-year/third-model` changed.

## Questions left open

The two texts do not settle these meetings. In each the reading was taken that changes least. Where a line had to be written or changed for it, the line is named.

| # | Question | Reading taken | Other reading | Price of the one taken | Price of the other |
|---|---|---|---|---|---|
| 1 | **A token that is not good, answered in time by the network with 9: does the answer mark the block?** | No. The mark is a sign of life of the issuer (HR-S20), and the issuer was not asked. `STANDIN-124`, `-125`, `-160`, `ENGINE-OPS-355` | Yes, any answer in time marks | VS9 has to know which tokens were good, so the checker replays the `CREDENTIAL` records and the months | The network's own refusal passes for a sign of the issuer. A block ends too early, and the network lends more in an outage |
| 2 | **A virtual card and a late issuer** | Version 12 stands: the network declines with 7, and no late yes follows a 7. No line changed | The network approves within its own limits, and the late yes takes the amount from `card_left` | A single-use number fails whenever the issuer is slow | The network needs the lock, the limit and the state of the card, bytes that only the issuer may read; or a card can be overdrawn |
| 3 | **Which number does the late answer name?** | None. Bytes `84..128` and `secondary_value` are 0, and the request says it. `STANDIN-104`, `-109`, `WORLD-1439`, `-1458`, `-1464` | It copies number and presentation of the request | The record alone does not say under which number the yes was given | The evidence value is tied to the authorization leg. It would need a rule of its own, or be a copy that nobody checks |
| 4 | **Which number does the report name?** | None, as in version 12 (`TOKEN-010`). A late request with a bad token has the log entry 9, so its refusal is reported too (`WORLD-1441`) | The `ADVICE` carries it | An issuer that reads reports alone cannot tell the token | `TOKEN-010` and the form of the `ADVICE` change |
| 5 | **Does a late request that the front refuses, or whose token is bad, get a late answer in the generated world?** | Yes, by the letter of `WORLD-1436`. It answers no entry 6 and changes nothing | None is written | A few records that no real issuer would send | One condition more in `WORLD-1436`, and `WORLD-1442` counts less |

What the texts do settle, and is now written out in `stand-in-complete-design.md` §11:

- **Token or card limits?** A good token is judged by the account's block limits. A token has no limit of its own.
- **Reversal and parts.** The network's sum and number are not given back. A report is compared with the amount of the request, not with what a reversal left. Ruling A holds for both stands: a part that comes before the report ends an approval with response 6; one with 12 has its hold open, and the part leaves the rest held.
- **Interest and refunds** are untouched by block, mark and break.

## What the fresh reader should look at first

1. **Questions 1 and 5**, and whether the lines named there say the reading taken.
2. **`STANDIN-179`**, a new line: the form of VP2 at version 17, the counterpart of `LIFE-105`.
3. **The manifest** (`WORLD-1452`). Versions 7 and 17 both put lines "directly after" `advice_delay_max_s`, `records_advice` and `advices_beyond_range`. Those of 17 now stand first. `WORLD-497`, `-629` and `-630` therefore end at 12 and `-1452` speaks for 17.
4. **The order at one timestamp**: a late answer stands after a `CREDENTIAL` (`WORLD-992`, `-1438`, `-1460`).
5. **A chip on every request of the examples.** The author's examples say nothing of the card, and version 10 refuses such a request. The head of `stand-in-complete-examples.md` now gives each request a chip with the right value. The model does not know the bytes, so this is by reading alone.
6. **Which lines end at 16.** I ended eight in the engine, world and proof leaves that the author could not know: `ENGINE-OPS-214`, `-217`, `-218`, `TICK-131`, `SETTLE-161`, `WORLD-480`, `-482`, `PROOF-1847`. Is one missing?

## The word left to this step

In §16 of the design: a change into version 17 in the middle of a year. The text spoke of the change from 6. It now says that the change is possible only with a rule for an outage that spans it. No such change is offered, from any version (`ENGINE-RUN-445`, `-446`).

## Numbers moved

ENGINE-OPS 100–116 → 351–367, TICK 46–49 → 221–224, SETTLE 93–97 → 261–265, RUN 235–240 → 441–446, WORLD 539–603 → 1421–1485, PROOF 1378–1418 → 2191–2231, RULES-STANDIN 92–178 unchanged. Mutation kinds 65–74 → 164–173 (125 to 163 name no kind yet; 124 in all), draw concern 17 → 38, W22 → W37, rank 8 → 13. Engine section 21, world section 25, proof section 27.

**Seven lines are new**: `STANDIN-179`; `ENGINE-SETTLE-266` (which approvals and refunds are due), `ENGINE-RUN-447` to `-449` (kinds, fields, parameters at 17); `PROOF-2232` (kills of version 17 counted by themselves), `-2233` (defaults for a set of a lower version). The last six say for 17 what version 12 says for itself.

4,005 requirement lines before, 4,237 after: 232 of version 17. None of either text is missing, no marker `[x]` or `[ ]` changed.

**The draws follow the concern number.** `standin-days` is therefore another stream than in the text alone: 12,231 records instead of 12,214, 208 reports of a refusal, 189 after the mark, 111 breaks. The rest of its floor is unchanged. Its settings for versions 7 to 12 are such that nothing of them happens in it.

## The old lines against version 17

**By script** (`checks/old_lines_v17.py`, with `checks/j17.py`): 88 predicates from the words of older lines, tested at every record, TICK and checkpoint of 119 examples, S73 to S127 and those of version 6 played at 17. 422,444 tests. **No line that is open at version 17 is broken.** Ten controls, lines or readings that end below 17, are all broken, by 1 to 88 examples.

- The model is the author's with the approvals of version 7 below it, made for this check. So lines of version 7 are tested. Lines of versions 8 to 12 are tested only where they speak of bytes that stay 0 here.
- Three predicates were first written wrongly, not the text: a flag on a declined approval that a clearing makes is allowed; `STANDIN-032` holds for the low five bits of byte 38, as the head of the version 17 lines says; `STANDIN-054` had been ended already.
- Seven predicates had fewer than 5 cases.
- Lines that compare two runs, and lines of the world and proof leaves, are not in it. Those I read.

## Lines ended twice

On 21 lines both sides had set an end: 13 of `RULES-STANDIN`, 6 of the engine leaf, `RULES-WIRE-104` and `PROOF-1376`. Each keeps the earlier one.

## Pieces settled by hand

57 conflicts: `merge_help.py` settled 24 and left 33, which I settled by hand, without a helper: the 21 lines above and the head of `stand-in-specs.md`, nine places in `rules-design.md`, `WORLD-304`, and one expression in `standin_docs.py`.

## Sentences changed for meaning

@@MEAN@@: @@OWN@@ lines of version 17, @@OLD@@ lines of the line, and @@DES@@ sentences of design documents, decisions and examples. Annexes 1 and 2 have each with its old and new words. In @@LISTS@@ more lines 17 was added to a list or a range alone.

## Checks

| Check | Result |
|---|---|
| `joined_check.py --landed 1,…,12,17 --read` | no errors; 46 lists and 7 sentences to read, all right as they stand |
| `complete_docs.py lines`, `facts`, `planted` | ok; 4,237 lines, 71 older ones end below 17; 152 numbers; all 152 changed ones noticed |
| `complete_check.py examples` | 55 of 55 in both models, 2,003 values; the 68 of version 6 at 17, 1,959 values |
| `complete_check.py vectors`, `planted` | 100 vectors, 0 differences; ok |
| `complete_world.py` | floor, manifest lines, W21, W37 and the kinds 164 to 173 as the documents say; SHA-256 of the model's stream `33e98ae4…480ff8` |
| `tokens_docs.py`, `tokens_check.py`, `tokens_world.py` | ok; 40 of 40, 1,093 values |
| `front_docs.py`, `front_check.py examples` | ok; 35 of 35, 1,105 values |
| `standin_docs.py`, `standin_check.py examples` | ok; 72 of 72, 2,006 values |
| `change_docs.py`, `refunds_prose.py`, `parts_prose.py`, `interest_prose.py` | ok |
| Rust, `proof-core` and `proof-errors` | @@RUST@@ |

## Not verified

- **No model has version 17 on versions 8 to 12.** What a late answer or a block does beside a token, a virtual card, a refund, interest or a forged request is by reading. No example, fixture or named stream has one of these meetings; two rows in proof §27.6 say so. The five questions above are among them.
- The lines marked for question 1 have no example. The joined model should get one: a bad token in time during a block.
- `complete_check.py`'s vectors and examples have no presentation bytes. Whoever gives them to the pipeline has to add them.
- The digest of `standin-days` waits for the generator in Rust; the model's stream has no presentation.
- `misreadings` and `raised` of the version 17 scripts were not run after the join. The models did not change.
- The 24 pieces that the script settled were checked by the scans and the document scripts; I did not read each again.

## Changes to scripts

- `complete_examples.py`: bit 3 of `legs` is left out of the comparison, since these models have no parts; the second table of older examples is not read.
- `complete_docs.py`: the joined numbers. `lines` no longer compares with an old commit. It asks that each older line that ends at 16 stands in a table with its counterpart.
- `complete_world.py`: draw concern 38, rank 13.
- `standin_docs.py`, `front_docs.py`, `tokens_docs.py`, `change_docs.py`, `parts_prose.py`: patterns, versions and counts for the joined text.

## Clock

Start 13:18:06, merge committed @@END@@. No suspend in between. No helper.
