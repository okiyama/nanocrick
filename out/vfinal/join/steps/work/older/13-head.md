# Step 13: version 13, kinds of authorization

Worktree `/home/julian/Projects/nanocrick-line`, branch `cc/line`. Not pushed.

| | Commit |
|---|---|
| Head before | `19c2eed3` (step 11) |
| The text's head | `e26ff640` on `cc/v13-text` |
| Renumbered copy | `6a2269c8` on `cc/line-in-v13-text` |
| **Head after** | **`@@HEAD@@`**, the merge |

No file under `crates/`, `conformance/`, `gym/card-year/src`, `gym/card-year/tests` or `gym/card-year/oracle`, and not `BREAKS.md`, differs from `19c2eed3`. Proof §6.6 is the same byte for byte. `gym/card-year/third-model/joined/` and the vector files of the other versions are untouched.

## What the texts do not decide

None of these is ruled here. "As the line has it" is what its words give now. All values come from version 13 on the joined model A (`third-model/approval-kinds/kinds_joined.py`) and cases 1 to 5 from `checks/questions_v13.py`, which plays them on it: one model, not two. Account 0 has a limit of 100,000; the estimate is 15,000 on 1 Jan 09:30, and the extending request comes on 20 Jan 09:30.

| # | Question, with the smallest case | As the line has it | The other value |
|---|---|---|---|
| 1 | **A late answer of 0** (17 on). An extending request for 0 comes late, the network says yes (6), and the issuer's `LATE_ANSWER` has the amount 0 | Dead letter, reason 11: `WIRE-073` lets 0 pass for a request and an advice only. The extending approval keeps `response` 6 and `state` 0 `PENDING` for good; the estimate's term does not start again (`settled_s` 122,400) | Accepted: `response` 12, `state` 6 `SERVED`, `settled_s` 1,764,000. **It matters for the generator:** a world of version 17 or higher with estimates can draw such an answer, and a dead letter makes `generate` fail with exit 70. Either the line takes the 0, or the generator sends none |
| 2 | **The end of a block when an approval has joined a bearer outside it** (17 on). Extension of 10,000, late, advised at 09:40; a request for 100 at 09:50; the block ends at 00:00 | `STANDIN-151` and `-162` read `request_amount`, which the join has set to 0: sum 0 against `standin_sum` 10,000, so `standin_breaks` becomes 1 on a right table | 0, if the block compares the amounts of the records |
| 3 | **A single-use virtual card, extended.** Extension for 0 by the same number | Refused, `response` 9, `state` 3: the card is used up. The estimate stands until its term ends | Approved for 0, and the term starts again |
| 4 | **A virtual card with nothing left, extended for 0** (20). Limit 10,000, estimate 10,000 by the card, raised by 5,000 without the card: `card_left` is −5,000 | 10 (`DECLINED_CONTROL`), because 0 is more than −5,000. `LIFE-154` forgives an amount of 0 the credit line, not the card | 1 |
| 5 | **An extension for 0 costs a point** (20), when it is claimed and not proven | It does: `entry_points` 1 → 2. `ENTRY` lines name no amount | It costs none, since it asks for no money |
| 6 | **What the evidence value covers.** It is worked out over the fields of version 10; `kind` and `first` are not among them | A record whose mark was changed on the way still counts as proven | They are covered, and version 10's formula changes for 13 and later |
| 7 | **VS2 and VS7** say that the sum is not below the count. With requests for 0 that is false | "The sum is 0 when the count is 0", one direction only | A lower bound that leaves requests for 0 out needs a count of its own |

Questions 5 to 8 of `approval-kinds-design.md` §17 have 1, 2, 3 and 6 for the owner.

## What the fresh reader should look at first

1. **`LIFE-217`: an `ADVICE` of amount 0 is accepted from 13 on.** The text's design says that the network reports an extending request for 0, and no line of it lets the report in: `WIRE-073` and `STANDIN-023` dead-letter it. I wrote the line with its exception in `WIRE-073`, `OPS-247` and `WORLD-1073`. Example J1. It makes one older statement false: S42's `ADVICE` of amount 0 at version 17 is dropped and no dead letter. `stand-in-complete-examples.md` has a paragraph for it.
2. **`WORLD-1104` and `-1105`.** Neither text says how an extending request is presented, which number it carries and under which key its answer time is drawn. I wrote: as the estimate, and with its place among the extending requests. They touch the generator only.
3. **A hold of a virtual card that a request without the card raises** (J3). `ENTRY-029` and VE5 say that the 3,000 are taken at the join, since the hold is that of a marked approval. Only reading found this case; J2 and J3 are its examples.
4. **Lines that 17, 20 or 21 replaced and that 13 replaces too.** Each has to hold at exactly one of 12, 13, 17, 20 and 21. The pattern: 13's line says "13 to 16" where 17 has its own, and the line of 17 builds on 13 and not on 12. `complete_docs.py lines` found three that I had missed: `LIFE-191`, `LIFE-197`, `OPS-245`.

## Settled as the brief asked

| Point | What the line has |
|---|---|
| "to 12" | Means "up to the version before mine", and is right on the line: 12 is on it. 13's base is version 12 in rules, engine, world and proof |
| Start of term | Rests on `LIFE-117`, "where `R` is 7 or higher, … sets `settled_s` to `now`". Planted wrongly (the time of the request), 69 of the 82 examples show other values; as the line has it, all 82 are right |
| `legs` bits 6 and 7, `flags` bit 3, state 6, payload `33..36` (record bytes 97 to 99) | As `ALLOCATION.md` gives them. Nobody else has them: 17 writes `flags` bit 5, 20 writes AUTH 39 and APPROVAL byte 1 bit 7, 21 writes no slot |
| APPROVAL `44..48` | `first_number` at `44..46`, `first_day` at `46..48`. `TOKEN-063` and `ENTRY-040` forbade a record to change 44 and 45; they except them now. AUTH `46..48`, which `ALLOCATION.md` gives to version 18, is another slot. `rules-design.md` §12 is amended |
| APPROVAL byte 1 | Whole. Version 13 does not touch it |
| Given to this area and not used by its text | APPROVAL `36..40` (`added_amount`) and record kind 13. `ALLOCATION.md` can take them back |
| Fork 12 | "VK10 would have to go" now reads that it would have to be weakened to bounds |
| The 34 moved lines | Below |

### `renumber.py` and the lines that moved

`moved.py` (a copy that reads this clone, against `19c2eed3`) prints 34 of 174 changed lines as moved, 7 `OPS`, `TICK` and `SETTLE`, 4 `PROOF` and 23 `WORLD`, all with the offsets that `renumber.py` uses. The five moved ids that new lines cite, in the renumbered copy `6a2269c8`:

| On the text branch | New line there | Cited in the copy as | In the copy's line |
|---|---|---|---|
| `WORLD-503` | `WORLD-576` | `WORLD-629` | `WORLD-1068` |
| `WORLD-504` | `WORLD-576` | `WORLD-630` | `WORLD-1068` |
| `WORLD-511` | `WORLD-580` | `WORLD-637` | `WORLD-1072` |
| `WORLD-519` | `WORLD-583` | `WORLD-645` | `WORLD-1075` |
| `WORLD-520` | `WORLD-584` | `WORLD-646` | `WORLD-1076` |

On the line `WORLD-1075` and `-1076` still cite these. `WORLD-1068` and `-1072` no longer do: the first names the lines of version 13's own manifest, the second says W3 in full. The inspector's other four: `PROOF-1327` is `-1460` and `WORLD-468` is `-594`. `ENGINE-TICK-031` and `ENGINE-RUN-231` are on the line under their own numbers; the first ends at 5 there, which is the earlier end and right, and the second was not changed by version 13.

## Kinds of authorization and versions 8 to 12, 17, 20 and 21

| Meeting | What I did |
|---|---|
| **8 and 9.** `REFUND-055`: a step changes none of the bytes 0 to 31 and 36 to 47 of an approval | Excepts what `LIFE-190` names: bit 6 of `legs`, `request_amount`, `first_day` |
| **10.** Record bytes 86, 87 and 96 to 127 must be zero | `FRONT-005` and `-010` end at 12; `LIFE-139` and `-143` leave 97 to 99 out |
| **11.** A dispute names an approval that has been joined | It asks for a posting, and a joined approval (`SERVED`) has none: state 8. `DISP-042` names the join rule in the order of the step |
| **12.** What a use of the card is | Each request counts when it is approved; a join moves the use from the one approval to the other. Examples J2 and J3 |
| **17.** The base of the count per block, state 6 in the report rule, `LIFE-112` | `STANDIN-066`, `-067`, `-074`, `-096`, `-100`, `-116`, `-138`, `-151`, `-157`, `-158`, `-166`, `-169`, `-170`, `-179` |
| **17.** VS4, the largest amount answered by the network | False for a bearer, whose `request_amount` grows. `STANDIN-076` takes the amount of the record |
| **20.** What is given back | `ENTRY-029` and `-030` speak of a join too |
| **21.** A leg that names a number | `kind` and `first` stay as they come: request numbers are the account's, so nothing has to be resolved |
| **Worlds of 17, 20 and 21** | They have the eight settings of 13. Their named sets keep `estimate_permille = 0`, so their counts stand |
| Numbers of a manifest | 146 lines at 13, then 159, 170 and 172 |
| Mutation kinds | 125 to 135 are version 13's: 160 in all |
| The allocation test (proof §11.4) | 72 cases. The count of 56 had left out disputes, `limited` and `resolved` as well |
| **Older example rows** `R = 13`, "refused" (tokens T39, entry limits E35) | They give 25 |

## The old lines against version 13

- **Versions 1 to 7** by the lane's `kinds_lines.py`: 79 streams of the examples, 14,632,429 tests, 134 lines by script and 32 by the invariant checker. 3,870 of 4,467 older lines are in force at 13; none of those tested is broken.
- **Versions 8 to 12, and 17 and 20 with 13 below them** by `checks/old_lines_v13.py`: the predicates of the checks of 12, 17 and 20, on the 82 examples at version 13 (70 predicates, 2,877,592 tests), 17 (76; 3,052,621) and 20 (92; 4,523,365). The first run named 12, 12 and 11 predicates as broken. Five are of lines that except version 13 (`WIRE-073`, `AUTH-033`, `AUTH-039`, `REFUND-055`, `TOKEN-063`): with the exception written into the predicate they hold. The others have ended below 13 or speak of an amount of at least 1; the script names each with its reason. 0 faults.
- **In the other direction** by `kinds_joined.py`: the examples of 12, 17, 20 and 21 with version 13 below them. 40, 56, 46 and 23 played, 7,203 values. One differs: S42, above.
- Versions 8, 9 and 11 beside 13 have no example of their own. The joined model has refunds and interest but the examples have `rate` 0 and no refund; it has no disputes. That part is reading.

## Examples of the joined version

`approval-kinds-examples.md` ends with J1 (an extension for 0 that the network answers, with its advice), J2 and J3. Its 82 examples hold at versions 13, 17 and 20 with a chip read by each request: 8,596 values each, 0 differ. The head of the page says so.

## Numbers moved

LIFE 117–202 → 131–216, OPS 90–95 → 241–246, TICK 44–49 → 141–146, SETTLE 95–101 → 191–197, RUN 236–245 → 361–370, WORLD 549–610 → 1041–1102, PROOF 1374–1426 → 1881–1933. New: `LIFE-217`, `OPS-247`, `RUN-371`, `WORLD-1103` to `-1105`. Dropped, since a line of the line says it: `LIFE-150`, `LIFE-214`, `RUN-361`, `WORLD-1041`. 4,845 requirement lines before, 5,077 after. None of the line's is missing.

## Pieces settled by hand

176 conflicts; 70 were left after the script. Most are lists of versions, or a bound on both sides. `parts_world.py` lists the mutation kinds of version 7 as 65 to 79 and not "from 65 on".

`card-year-design.md` §8.1 has the two sources that version 13 brings (the network's rules on authorization and its manual for the switch) and §8.2 the two paragraphs of the official comments on holds; §9 has a row on a purchase that is spread over approvals.

## Checks

@@CHECKS@@

## Not verified

- **One model, not two,** has version 13 together with 10, 12, 17 and 20. `kinds_a` and `kinds_b` are two and stand on version 7.
- `kinds_world.py` generates without presentation, interest, refunds, disputes and numbers. The counts that world §21 gives for `stays` come from it; the set switches these off, but the bytes of a leg with an evidence value are others, so its digest has to come from the built generator.
- The new mutation kinds on worlds of 17, 20 and 21 were read and not run.
- Nothing of version 13 is built; markers stand as before.

## A fault in the lane's stream generator

`kinds_check.py compare 200` named one violation, on the text's own models: stream `regular 22` ends with flags 6 on an approval, where `LIFE-209` promises 0. The author had run seeds from 1,000 and the inspector from 9,001; this one is 22. The line is right. The generator counted with an extending request that it then did not send, because it came too late in the range, and let a claim follow it after the hold had ended. `kinds_streams.py` now asks first. Of 400 seeds one had a flag before, none has now. The stored vectors are unchanged.

## Changes to scripts

New: `approval-kinds/kinds_joined.py`. `kinds_check.py` plays the version 7 examples without a network in them; `kinds_lines.py` has the new first numbers; `kinds_prose.py` the new sections and three field names. `tokens_docs.py`, `front_docs.py`, `complete_docs.py`, `numbers_docs.py`, `standin_docs.py`: version lists and counts that grew, for 11 and 13.

