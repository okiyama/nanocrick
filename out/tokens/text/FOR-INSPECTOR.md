# Rules version 12, tokens and virtual card numbers: for the inspector

Branch `cc/v12-text`, base `cc/fop-text` at `8834ce61`, head `e80b6235` (first round: `ace46660`), not pushed. **What the second round changed is in "Fix round" at the end; where an older section differs, that one holds.** Worktree `/home/julian/Projects/nanocrick-v12-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/tokens/`, with one line of `third-model/front-of-path/front_docs.py`. Source: `origin/claude/sk-tokens-vcn` at `d3dcc9c5`, a decision draft nobody had reviewed. My review of it is `REVIEW-OF-DRAFT.md` here: 35 findings, each settled in the text or stated there.

Read in this order: `rules/tokens-design.md`; `rules/tokens-examples.md` (T01, T05, T07, T10 to T19, T21 to T23, T25, T27 to T29, T31, T34, T37, T40); `rules/tokens-specs.md`; `decisions/tokens-and-virtual-cards.md`; then engine §12, world §16, proof §18.

## Where the text differs from the rulings page: please decide

**A `CREDENTIAL` for an account that is not open takes effect.** The page says "no effect and counted, by the rule versions 1 to 5 already have". The tree has no such rule. Its rules are the opposite: a `LIMIT_SET` for such an account sets the limit (`LIMIT-010`), a payment is credited (`WIRE-134`), a clearing is posted. No counter exists. And the network could not obey: whether an account is open is a byte of the issuer, which `card.network` may not read, so tokens and virtual cards would behave differently. The text follows the rule that is there. In time nobody gains a purchase by it, since a request on such an account gets code 3 or 9. When the issuer is late, the network approves a good token there with code 6 (T27, request 1), as it approves the card itself since version 6. Fork 1 below has the case and the cost of the other reading.

**T2, the masks.** Followed: chains of versions 1 to 11 declare what they declared. What it costs is said in engine §12.1. A mask holds for every slot kind, so from version 12 on ownership verification is silent when `card.network` writes `state`, `response`, `hold` or `flags` of an approval, or `card.issuer` a late fee on a ledger. `OPS-135`, `-136` and the single steps of proof §18.3 take its place, with a defective operator for each mask.

| Operator | Bytes at version 12 | Mask |
|---|---|---|
| `card.edge` | none | 0 |
| `card.network` | `32..40`, `48..56` (tokens) | `0x00FF_00FF_0000_0000` |
| `card.limit` | `40..48` | `0x0000_FF00_0000_0000` |
| `card.issuer` | `0..32`, `56..64` (virtual card) | `0xFF00_0000_FFFF_FFFF` |

The masks of the code (`src/ops/`) are those of versions 1 to 4 and agree with the first column of engine §12.1.

## What was run

See "Fix round".

**Rust: not run**, as the brief says. No `.rs`, `.toml`, `README.md`, `RESULTS.md` or `BREAKS.md` differs from the base. By search, two tests read a document I changed: `tests/proof-errors.rs:164` (the table of defective subjects of proof §6.6) and `tests/proof-core/versions.rs:606` (world lines that name the scale `release`). Neither text is in my diff. Please run `proof-core` and `proof-errors`.

## Claims to check

1. **One order of the tests** (design §5.2). In time: route 4, number 9, open 3, request limit 5, controls 10, funds 2. Late: route 4, token 9, virtual card 7, overtaken and limits 7. A refused leg comes to none of them. T29 has every pair; `tokens_docs.py` works both tables out from a model.
2. **Only a logged code 1 lowers `card_left`** and ends a single use; nothing gives it back (`TOKEN-050` to `-054`; T10 to T23).
3. **Beyond the log** a request uses nothing (T18). The draft was silent.
4. **A stream without numbers** gives the same bytes at 10 and 12 (`TOKEN-004`).
5. **The state of a word only rises**, whatever the order of the records (T05, T06). An end before the issue loses the number for the year.
6. **No date on a request ends a number** (T31, T32): item 235 is stated as a price.
7. **The network reads two token words and never the issuer's bytes** (`OPS-137`), so a late virtual card gets 7 whether it is good or not (T25).
8. **The 17 bounded lines of `engine-specs.md` have counterparts** in the table before `OPS-123`; `TICK-039`, `-043` and `-045` are easy to miss, since they say "no other byte".
9. **T1.** I searched the tree for every sentence that could be read as a token being swapped for a card number and found none outside my files. `card-year-design.md` said "an account is its number"; it says "its slot" now.

## What no check sees

Design §9: a number that is left out; which number an approval came under; two legs that disagree; a `CREDENTIAL` that is lost or late; who sent it; the use of a claimed number by a stranger; the month of a step that did not come; one false TICK that ends everything.

The invariants need the comparison beside them. 15 rows of the table in proof §18.6 are marked as missed by every invariant over the example that names them. On the first 8 streams that show them, 16 of the 69 give no violation.

## Changed against the source, and why

- **The channel byte is gone.** The entry mode of version 10 takes its place (T5), and payload `32` stays free.
- **One order for all three numbers.** The draft tested a token before the open account and a virtual card after it.
- **A virtual card is good by keyed, on file and online only.** The draft let a terminal read it. Mastercard Rules 6.6 says it cannot be read electronically.
- **A late virtual card gets 7** (ruled). The draft gave no code.
- **Class 0 on a record is malformed.** In the draft the card's own number meant the same as 0.
- **`CREDENTIAL` has a layout**, with 99,999,999 where there is no limit, because `WIRE-073` rejects 0 on every data record.
- **No amount for requests beyond the log**, and `op_scratch[1]` = 6 for a refused token, in time or late.
- The controls come after the request limit and before the funds; codes 9 and 10 are told apart by whether the number is good or what the owner allowed.
- The decision page is a decision, without questions, status or story.

### What reading outside sources changed

Read as text: Mastercard Rules (1 December 2026) 6.1.4, 6.6, 9.2.4, 9.3.1; Transaction Processing Rules (9 June 2026), definitions, 2.2.2 and the rule on resubmitted requests; Security Rules and Procedures (4 August 2026), the parts on tokens. **Not opened:** the framework in which the networks describe tokens. No PDF and no extract is in git.

| Statement | Result |
|---|---|
| The network keeps the mapping and validates a token's cryptogram when there is one | **in the text** (6.1.4) |
| A token is good for the purpose it was made for | **in the text** (9.2.4); which entry mode belongs to which kind is a house rule |
| A token on file is bound to its merchant | **in the text** (9.3.1) |
| A virtual account cannot be read electronically | **in the text** (6.6); the list keyed, on file, online is mine |
| Amount, merchant and single-use controls of a virtual card | **not in the text**: it says that the issuer tells the holder how the number may be used |
| Layout, classes, answer codes, months, who answers for a virtual card when the issuer is late | **not in the text**: house rules HR-T1 to HR-T15 |

## Numbers taken

`RULES-TOKEN` 001 to 080 without 036, 039, 074 and 075, which name no line; `ENGINE-OPS` 123 to 139; `ENGINE-TICK` 047, 048; `ENGINE-SETTLE` 094; `ENGINE-RUN` 240 to 244; `WORLD` 602 to 646; `PROOF` 1434 to 1479. World property W23, draw concerns 20 and 21, mutation kinds 76 to 84. Defective subject D39, claim T1. House rules HR-T1 to HR-T15. From the allotment: rules version 12, record kind 12, response codes 9 and 10, AUTH `48..64`, `secondary_value` on `AUTH_DECIDE`, `AUTH_RECORD` and `CREDENTIAL`, VT1 to VT7. No slot kind, no run parameter. Untouched: bit 7 of APPROVAL byte `1`, AUTH `39` and `46..48`, payload `22..24` and from 32 on of an authorization leg. No number in `BREAKS.md`: no break was found.

## Meeting the neighbours

The inspector's table (INSPECT.md, "What will collide at the merges") replaces the one that stood here: v9 is `c9e66137` there and v11 `78a76198`. All of these branches have moved again since (v9 `0a0e6de1`, v11 `d68ac8cf`, v7 `de7851bc`, v8 `01e71e5e`, v13 `c73777bb`). The ids are given anew at the join by its own script, so I counted no further.

Needs of later areas are in design §12, one row each. Two for the merges below me: a reversal (7) and a refund (9) give a virtual card nothing back, and each needs a sentence and a case of its own. "10 or 11" in a bounded line is true when version 11 lands only if 11 leaves that line alone.

## Shared-file changes to revisit

All made by `shared_edits.py` and `edits.py` in this folder. New text stands in files of its own or in engine §12, world §16 and proof §18. Beside these:

- **Lists of versions** that ended with 10 end with 12, in the four leaves and the parent.
- `rules-design.md`: header, version table, §1, check 5, the zone `48..64`, §5.3, the codes, §6, the pointers to VT1 to VT7 and to the examples, §9, HR-18, HR-19, HR-23, HR-24, the row on tokens in §12, the map, the references.
- `front-of-path-design.md`: bit 7 of `presentation` was kept for a virtual card number. By the allocation it is not mine, so two sentences now keep it for limits by the way a card was presented.
- `front-of-path-specs.md`, `stand-in-specs.md`: a sentence each in the header, and the bounded lines.
- `engine-design.md`: a paragraph after §2's table, two rows of the table of operators, the sentence on bytes `48..64`.
- `world-design.md`: §1, the terms, §5.1 (one rank), §6.1, W23, the draw concerns, the kinds, §11. **Mended:** §7.1 said that version 5 has the codes "5, 6 and 10", which came from version 10's edit of the lists; `WORLD-109` had lost two commas the same way.
- `world-specs.md`: lines of version 10 that said "is 10" of settings, manifest lines and W22 say "10 or 12".
- `proof-design.md`: the flag, the manifest reader, one sentence of §17.1.
- `card-year-design.md`: two hops, area 9, a paragraph on it.
- `front_docs.py`: reads the count of kinds of version 10 at another place.

## Forks taken, for Julian

Small cases by hand; values are the card year's own. The first four are the points the coordinator decided at launch.

1. **A `CREDENTIAL` for an account that is not open: takes effect** (page: no effect, counted; see the top). Case: a virtual card of 100.00 is issued at 23:00 and the account is opened at 23:10; a purchase of 60.00 the next day. As written: approved, 40.00 left. Other reading: 9, and since an issue is not repeated by itself, the card never exists. *To reverse:* `TOKEN-028`, one test in `card.issuer`; for tokens the network would need the issuer's byte, or a second engine rule.
2. **The card's own number cannot be ended or issued again.** (The inspector agrees for this version and expects a specialist to call it the largest gap, since blocking a lost card is the first thing an issuer does.) Case: a card is lost, a stranger types its number for 80.00: approved, as in version 10. The other reading needs a word on the account, and AUTH is full. *To reverse:* a slot, and a test on every request without a number.
3. **A record without a number is a request by the card itself.** Case: a virtual card with 50.00 left; its holder's account is read off the number and 500.00 is asked for without it: approved (T34). The other reading, every authorization must carry a number, closes this and makes every stream of versions 1 to 10 malformed. *To reverse:* `TOKEN-008`, class 0 allowed, the generator.
4. **A virtual card and a late issuer: code 7.** Case: 20.00 by a good virtual card with an issuer that is silent: declined with 7, as is 200.01 by the card itself above the network's limit. The codes do not tell the two apart. The state does not tell them apart either, because the approval keeps no number. Only the stream does, as the rulings page now says. *To reverse:* one of the codes 11 to 14, which belong to others.
5. **What was approved is gone** (T4, ruled). (The inspector: safe, and unlike life, where an issuer gives the rest back; reopen it with reversals. Version 20 does so.) Case: limit 100.00, approval 100.00 at a petrol pump, charge 40.00: 0 left. *To reverse:* a mark on the approval.
6. **The limit of a virtual card binds approvals, not charges.** Case: approval 100.00, clearing 250.00: 250.00 is posted (T23). *To reverse:* a number on the clearing.
7. **Virtual cards by keyed, on file and online only.** "Keyed" may be too much.
8. **The number before the open account.** Money is the same; the code differs. A wrong value is a dead letter before either.
9. **A number with a wrong digit is a dead letter and gets no answer.** A real network declines. My view: keep it, since a leg whose form is wrong is a dead letter everywhere else. The inspector's: a specialist will object. *To reverse:* cheap in the rules, but one more reason for code 9.
10. **A token in a merchant's file carries no keyed value.** Case: a stranger with the number asks for 30.00 as that merchant: approved, as claimed. A value there would change version 10's table. **The one I would ask a specialist about first,** and so would the inspector: only the merchant's number protects it, and here the merchant is a claim of the record.
11. **No year changes into version 12 or out of it.** In the words of `year-change-design.md` §3 (`79daa218`): possible, not offered. AUTH `48..64` is 0 at every barrier of the version below, and 0 says that no number was issued. Nothing would judge it.
12. **Refused numbers count toward the request limit** (T28), as claimed requests do. Refused legs no longer do.
13. **A sender without the key learns whether a virtual card is good, by claiming.** Case: a stranger types a virtual card's number for 0.01. Never issued or ended: 9. Good: approved, one cent gone, or 10 at another merchant. The same holds of a token in a merchant's file and of a checkout token without a confirmation. Of a device wallet token he learns nothing, and from a wrong value nothing at all; with a late issuer a virtual card always gets 7. No other code hides it, since the approval is the answer. *To close it:* every use of a number has to prove itself. That ends virtual cards by telephone, in a merchant's file and at an unconfirmed checkout, and changes version 10's table for a merchant's file. A limit on claims, as in version 20, only slows him down. The working reading stays: claims are allowed.

## For the builders

- `src/wire/consts.rs:6`: `RULES_VERSIONS` is a range up to 4. With 10 and 12 it is a list; `src/run/inputs.rs:55` prints it as a range, and `src/wire/plan.rs:245` compares with it as one.
- `src/ops/network.rs:11`, `src/ops/issuer.rs`: `OWNED_SLOT_BYTES` is one constant; from 12 on it depends on the run constants.
- `tests/ops/declarations.rs`: holds the masks; true to version 11.
- `src/world/request.rs`: the array of kinds and the match by version.
- `card.issuer` receives a `CREDENTIAL` of class 1 and 2 too and drops it without a write.

## Faults of the checking programs, found and mended

The rules and both models were right each time.

- **The replay by version 10** (`elsewhere`) gave 4 violations in 200 streams. It sent every numbered request beyond the log to a wrong issuer, but a late one with a good token is counted by the network there, as version 6 says (`stand-in-design.md` §5.3). Mended, with goodness taken from the records and not from a model's answer; the month is compared with the table's `last_settle_ns`. It still sees the fault it is for: with a planted model it fails on all 7 of 48 streams where the fault changes a table.
- **Two misreadings broke no example**: a token swapped for the card on egress, and a virtual card declined by the network that is not counted. T40 and T28 state them now.
- **`tokens_docs.py facts`** had five mistakes of its own at its first run, among them two order tables worked out from malformed records. The documents did not change for it, but for the count of manifest lines in the generator's program.
- The misreading runs came after the mended replay and use the final streams and examples.

## Not verified

- No Rust was written, and no line of version 12 was tested against a program.
- `PROOF-1451` (requests refused for a number that would be approved without one) was not counted over the streams of the suites. The floor of `credentialed` counts those within the credit.
- The digest of `credentialed` (`02c8a6fb…0170`) comes from the Python generator alone, and changes with the numbers of the draw concerns.
- What `hostile-credentialed` holds needs the Rust draw of targets.
- Both models, the examples and the checks come from one author. T36, T37 and T40 were worked by hand first; in T40 my own sum of `card_word` was wrong and the models found it.
- Prose that `tokens_docs.py` does not read was checked by reading only.
- I looked for contradictions in lines of versions 1 to 10 where they name a version, AUTH bytes, `secondary_value`, a response code, a mask, a record kind or say "no other".

## Fix round

31 December. Three commits on `cc/v12-text`: `c5ccda5a` (B1 to B4), `53984272` (the final rule of version 10), `91d6a398` (the rest). Everything was worked over version 10 as its branch has it at `7d730d73`, which is **not** merged; until the join the `FRONT` lines in this tree are the old ones and contradict the text of version 12 on a refused leg.

### The blocking findings

| | What was done |
|---|---|
| B1 | `OPS-080` ends at 11 and has `OPS-129` as counterpart |
| B2 | `WORLD-509` stands beside `WORLD-640` in the world's table of exceptions |
| B3 | W11 covers a `CREDENTIAL` whose `domain_id` is not an AUTH slot: §16.5, `WORLD-511` with its new counterpart `WORLD-645` |
| B4 | proof §18.3, `PROOF-1462` and `-1463`: single records over three contents (full, open with numbers, open without). `tokens_check.py singles` shows it on model A: over the full content alone the faulty network is not seen at all, and the faulty issuer by the end of a virtual card only. Over the three, issue and end of every class show it, and the purchase. Engine §12.1 names every byte that loses the engine's check |

**Search for siblings.** 2,981 older lines; 2,713 have no bound below 12; 1,144 of these name something that version 12 touches; 561 of those I read, with 68 others (335 rules, 104 engine, 145 world, 45 proof), each cut short; 583 I did not. (This page said 655 and 489 before. That was wrong: a filter had dropped 26 rules lines from what I opened, and 68 lines were counted that are not among the 1,144.) The 583 ids are in `UNREAD-LINES.md` here. Found beyond yours: `WORLD-555`, and `rules-design.md` §3.2 and §3.4 without record kind 12. `tokens_docs.py lines` now looks for six such contradictions; each of eight bounds that I took away was found.

### The final rule of version 10

A leg that fails the keyed check is a dead letter, reason 11 at operator 0, in time or late, whatever its number is. **Both faults at once:** a number of the wrong form has the same reason at the same operator, so a leg with both is one dead letter and which test comes first cannot be seen (`TOKEN-008`, `TOKEN-080`). A number of the right form that is *not good*, with a wrong value, is a dead letter and not a 9.

- **A virtual card gains:** a forged confirmation at a checkout costs no log entry, no request number and no place under the request limit, and nobody asks for merchant or amount.
- **It loses:** a genuine confirmation whose value was damaged gets no answer at all. It leaves no log entry, so the same request sent again whole is answered (seen on model A). Typed, on file and unconfirmed uses are claims, and nothing changes for them. Numbers that are not good are still answered, logged and counted, so a stranger who types numbers can still lock a cardholder out (T28).

By hand first: T08, T09, T14, T25, T28, T29, T30. Both models agreed with every value at the first replay. `TOKEN-036`, `-039`, `-074` and `-075` fall away and stay gaps; VF1 to VF4 hold as they stand, so only V13 and VS5 have a form of version 12.

**Ids of version 10 that are gone and cited by version 12: none of the 24.** Its lines cite `FRONT-001`, `-011`, `-012`, `-015`, `-043` and `-051`.

### Mid-year, and the rulings page

Design §11 says *possible and not offered*, in the words of `year-change-design.md` §3 at `79daa218`. That file is not on this branch; the reference holds after the join. No sentence of mine says that a late decline shows its cause in the state: §5.2 says that the stream alone does.

### The findings that do not block

| | |
|---|---|
| 1 | Fixed: the exception in §7 is the run that needs a ninth digit |
| 2 | Fixed: `TOKEN-069` names the last good month, `TOKEN-067` what holds before the first step. In `-067` and `-070` the byte of `last_settle_ns` is 8 (they said 24, which you did not list) |
| 3 | Fixed: `WIRE-020`, `INV-013`, two sentences of the world design and one cell of engine §3, the last three from the base. A search over all changed lines finds no other |
| 4 | Fixed in `TOKEN-045`, `OPS-130`, `OPS-134`: "an accepted leg that differs from it only in `secondary_value`, which is 0, and `evidence_value`" |
| 5 | Fixed: engine §3, the sentences on bytes that no operator owns stand together |
| 6 | Fixed on this page |
| 7 | Fixed: design §12 names bit 7 of `APPROVAL.presentation` and says that the later area has to choose the leg. Version 20 has chosen the record leg |
| 8 | Fixed in part: `tokens_docs.py` compares requirement lines with the model: the version of each line, type and place of each field, codes and names, scratch note 6, entry modes, bounds of a `CREDENTIAL`, the sign and the money. The sentences around these still rest on reading |
| 9 | Fixed: (a) account 1 of T30 is never open and its token ends; (b) the ended token of T28 counts |
| 10 | Fixed, both faults of the base, since the lines are in my diff |
| Sources | Fixed: 6.6 and the single-use mark (advice code 41), 9.2.4 for device wallets only and no source for kind 3, the vault "may", the resubmitted request of the merchant, the public overview that was not used. I took these from your reading and did not open the texts again |
| Forks 2, 5, 9, 10 | Both views stand in the list of forks above |

Refused: none.

### The join

**Code lanes start only from the tree that is joined over the final version 10.** This branch alone still has the old `FRONT` lines and `OPS-107`, `-108` and `-110`, which contradict version 12.

`onto.py` in this folder makes all shared-file edits over the final version 10: `python3 onto.py 7d730d73 WORKTREE`, in a tree with version 10 checked out and my own files added (`rules/tokens-*.md`, `decisions/tokens-and-virtual-cards.md`, `third-model/tokens/`). A plain merge has conflicts in nine documents. I tried the script in a scratch clone: no place missed; `tokens_docs.py` and `front_docs.py` `lines`, `facts`, `planted` ok, `standin_docs.py` `lines`, `facts` ok; examples 40 of 40, vectors 0 differences, 24 streams 0 differences; the world with its kinds 76 to 84 as here. If versions 7, 8, 9 or 11 are in the tree before it, it prints what it misses. It also does what is easy to forget:

- The final version 10 lets `STANDIN-028`, `-031`, `-033`, `-039`, `-044`, `-046`, `-063`, `-077` and `OPS-081`, `-082`, `-089`, `-090` say "6 or higher". They end at 11.
- The final `OPS-113` ends at 11, with `OPS-130`, `-131`, `-134` as counterparts. It says that all three operators do as at version 6.
- In proof §18.6 the mutant "a number that is not good is answered before the value is tested" is no longer missed by the invariants, because the final VF4 sees it.
- `front_docs.py` has to accept "10 or 11" and "neither 10 nor 12", and to read the count of kinds elsewhere.

**What `tokens_docs.py` needs to stay whole at the join**, if ids are given anew: `NEW`, `FREE` and `CLASH` at its top, the ids in `requirements()`, and the ids in the patterns `OPS-123`, `OPS-124`, `WORLD-609`. If sections move: the headings "16. Specification Map" and "17" of the design, "### 12.6", "### 16.2" and "### 18.6". If kinds or versions come between: the pattern of `RULES_VERSIONS`, "the first 75", "version 12 the kinds 76 to 84", the list of versions in T39 (`R` = 11 is refused there), `ENDS` and `BELOW`. A rerun of `facts` names each place.

### What was run

Python 3 on the last commit, `nice`, two processes at most, no suspend in between. Rust: not run.

| Command | Result |
|---|---|
| `tokens_check.py examples` | 40 of 40 on both models, 1,093 values each |
| `raised` | 457 numbers and words changed, 376 rows deleted, one at a time: 0 not noticed |
| `planted`, `singles` | 13 images as wanted; the single records as under B4 |
| `write 40`, `vectors` | 60 numbers, 40 vectors, 3,322 records: 0 differences |
| `compare 200 N`, N = 0, 1000 | 400 streams, 100,639 records, 28,398 restarts, 7,179 legs that fail the keyed check: 0 differences, 0 violations. Without those legs each stream leaves the same tables and the same egress |
| `misreadings 80` | 69 misreadings, each breaks an example; 66 show on the 80 streams, so the command ends with code 1. The other three show on streams 80 to 399, run once more for these: the check digit on 18, a request beyond the log that uses the card up on 9, the date of a request on 1. 16 give no violation on the streams looked at, three of them because no stream of the 80 shows them |
| `tokens_world.py` | `credentialed` has 3,882 records, 1,484 requests, 1,004 with a number, 47 issues, 14 ends; sha256 `02c8a6fb…0170`; every line of the floor met; W22 and W23 clean |
| `tokens_docs.py lines` | 3,173 lines, 192 of version 12, 35 end below it, 2,803 older ones hold at 12: ok |
| `tokens_docs.py facts`, `planted` | 665 numbers and names at 352 places agree; each changed alone is noticed |
| `front_docs.py lines`, `facts`; `standin_docs.py lines` | ok |

**Documents that a Rust test reads.** `tests/proof-errors.rs:164` reads the table of defective subjects in proof §6.6, and `tests/proof-core/versions.rs:606` the lines of the world leaf that name the scale `release`. I compared both passages with the base by script: no byte of either changed, so no changed passage is read by a test. `PROOF-1451` is still not counted over the streams of the suites.

### After the second look

One more commit, `e80b6235`. Proof §18.3 states the `op_scratch` notes of a single record, `PROOF-1462` asks for them, and `PROOF-1463` asks that the faulty issuer is seen by the purchase too. `tokens_check.py singles` agrees with the inspector's table: with the notes the purchase in time shows it over *open with numbers*, with a zero in either note over nothing. Design §5.3 and §15, the decision page and fork 13 say what a sender without the key learns, and each cell was asked of model A. The design said in §15 that a forger learns nothing of `card_left`; that was wrong for one who claims.

## The changed lines, before and after

128 lines against the base `8834ce61`, no marker changed, none lost. "..." separates the places of one line; a word of context is given on each side.

### rules/rules-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-WIRE-124 | [x] | 5, 6 and ... and 10, then | 5, 6, 10 and ... and 12, then |
| RULES-WIRE-013 | [ ] | 5, 6 or ... or 10), in | 5, 6, 10 or ... or 12), in |
| RULES-WIRE-020 | [x] | or higher) and an ... 6 or | or higher), an ... 6 or higher) and a `CREDENTIAL` (`category_code` 12, which exists where `R` is 12 or |
| RULES-WIRE-074 | [x] | If a | Where the run parameter `R` is 11 or lower, if a |
| RULES-INV-013 | [ ] | or higher and its ... 6 or | or higher, its ... 6 or higher, and its bytes 48 to 63 where it is 12 or |

### rules/stand-in-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-STANDIN-018 | [ ] | 6 or higher, if | 6 to 11, if |
| RULES-STANDIN-026 | [ ] | 6 or higher, the | 6 to 11, the |
| RULES-STANDIN-029 | [ ] | 6 or higher, when | 6 to 11, when |
| RULES-STANDIN-034 | [ ] | 6 or higher, when | 6 to 11, when |
| RULES-STANDIN-072 | [ ] | 6 or higher, when | 6 to 11, when |

### rules/front-of-path-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| RULES-FRONT-043 | [ ] | or higher, when | or 11, when |
| RULES-FRONT-051 | [ ] | or higher, when | or 11, when |

### engine/engine-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| ENGINE-OPS-004 | [x] | `card.network` | Where `R` is 11 or lower, `card.network` |
| ENGINE-OPS-005 | [x] | `card.issuer` | Where `R` is 11 or lower, `card.issuer` |
| ENGINE-OPS-025 | [x] | The slot | Where `R` is 11 or lower, the slot |
| ENGINE-OPS-026 | [x] | `card.issuer` | Where `R` is 11 or lower, `card.issuer` |
| ENGINE-OPS-080 | [ ] | 6 or higher, when | 6 to 11, when |
| ENGINE-OPS-083 | [ ] | 6 or higher, when | 6 to 11, when |
| ENGINE-OPS-084 | [ ] | 6 or higher, when | 6 to 11, when |
| ENGINE-OPS-085 | [ ] | 6 or higher, the | 6 to 11, the |
| ENGINE-OPS-088 | [ ] | 6 or higher, `card.network` | 6 to 11, `card.network` |
| ENGINE-TICK-039 | [ ] | 6 or higher, when | 6 to 11, when |
| ENGINE-TICK-043 | [ ] | 6 or higher, `Settlement` | 6 to 11, `Settlement` |
| ENGINE-TICK-045 | [ ] | 6 or higher, when | 6 to 11, when |
| ENGINE-RUN-144 | [x] | 5, 6 or ... or 10, `Options::apply_version` | 5, 6, 10 or ... or 12, `Options::apply_version` |
| ENGINE-RUN-145 | [x] | 5, 6 and ... and 10, then | 5, 6, 10 and ... and 12, then |
| ENGINE-RUN-146 | [x] | 5, 6 and ... and 10, then | 5, 6, 10 and ... and 12, then |
| ENGINE-RUN-148 | [x] | 5, 6 and ... and 10, then | 5, 6, 10 and ... and 12, then |
| ENGINE-RUN-036 | [x] | 5, 6 and ... and 10, then | 5, 6, 10 and ... and 12, then |
| ENGINE-OPS-120 | [ ] | or higher, the | or 11, the |
| ENGINE-OPS-101 | [ ] | or higher, `card.edge` | or 11, `card.edge` |
| ENGINE-TICK-046 | [ ] | or higher, `Settlement` | or 11, `Settlement` |

### world/world-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| WORLD-005 | [x] | §2.7, §2.8 or ... or §15.1 the | §2.7, §2.8, §15.1 or ... or §16.1 the |
| WORLD-243 | [x] | 5, 6 and ... and 10, then | 5, 6, 10 and ... and 12, then |
| WORLD-244 | [x] | 5, 6 and ... and 10, an | 5, 6, 10 and ... and 12, an |
| WORLD-303 | [x] | 5, 6 or ... or 10, and ... 5, 6 or ... or 10, and ... 5, 6 or ... or 10, and | 5, 6, 10 or ... or 12, and ... 5, 6, 10 or ... or 12, and ... 5, 6, 10 or ... or 12, and |
| WORLD-304 | [x] | to 6 and ... and 10 an | to 6, 10 and ... and 12 an |
| WORLD-305 | [x] | 5, 6 and ... and 10, then | 5, 6, 10 and ... and 12, then |
| WORLD-344 | [x] | 5, 6 and ... and 10, an | 5, 6, 10 and ... and 12, an |
| WORLD-345 | [x] | 5, 6 or ... or 10 parameters | 5, 6, 10 or ... or 12 parameters |
| WORLD-346 | [x] | 5, 6 or ... or 10 parameters | 5, 6, 10 or ... or 12 parameters |
| WORLD-374 | [x] | 5, 6 and ... and 10, an | 5, 6, 10 and ... and 12, an |
| WORLD-375 | [x] | 5, 6 or ... or 10 parameters | 5, 6, 10 or ... or 12 parameters |
| WORLD-376 | [x] | 5, 6 or ... or 10 parameters | 5, 6, 10 or ... or 12 parameters |
| WORLD-377 | [x] | 5, 6 or ... or 10 parameters | 5, 6, 10 or ... or 12 parameters |
| WORLD-409 | [ ] | 5, 6 and ... and 10, an | 5, 6, 10 and ... and 12, an |
| WORLD-410 | [ ] | 5, 6 or ... or 10 have | 5, 6, 10 or ... or 12 have |
| WORLD-411 | [ ] | 5, 6 or ... or 10 have | 5, 6, 10 or ... or 12 have |
| WORLD-412 | [ ] | 5, 6 or ... or 10 whose | 5, 6, 10 or ... or 12 whose |
| WORLD-469 | [ ] | than 6 and ... and 10, an | than 6, 10 and ... and 12, an |
| WORLD-085 | [x] | 5, 6 or ... or 10), or | 5, 6, 10 or ... or 12), or |
| WORLD-088 | [x] | 5, 6 or ... or 10, and | 5, 6, 10 or ... or 12, and |
| WORLD-273 | [x] | 5, 6 or ... or 10, the | 5, 6, 10 or ... or 12, the |
| WORLD-276 | [x] | 5, 6 or ... or 10, the | 5, 6, 10 or ... or 12, the |
| WORLD-278 | [x] | 5, 6 and ... and 10 has | 5, 6, 10 and ... and 12 has |
| WORLD-279 | [x] | 5, 6 or ... or 10 lacks | 5, 6, 10 or ... or 12 lacks |
| WORLD-358 | [x] | 5, 6 or ... or 10, the | 5, 6, 10 or ... or 12, the |
| WORLD-359 | [x] | 5, 6 and ... and 10 has | 5, 6, 10 and ... and 12 has |
| WORLD-360 | [x] | 5, 6 or ... or 10 lacks | 5, 6, 10 or ... or 12 lacks |
| WORLD-361 | [x] | 5, 6 or ... or 10 manifest | 5, 6, 10 or ... or 12 manifest |
| WORLD-381 | [x] | 5, 6 or ... or 10, the | 5, 6, 10 or ... or 12, the |
| WORLD-382 | [x] | 5, 6 or ... or 10, the | 5, 6, 10 or ... or 12, the |
| WORLD-383 | [x] | 5, 6 and ... and 10 has | 5, 6, 10 and ... and 12 has |
| WORLD-384 | [x] | 5, 6 or ... or 10 lacks | 5, 6, 10 or ... or 12 lacks |
| WORLD-385 | [x] | 5, 6 or ... or 10 manifest | 5, 6, 10 or ... or 12 manifest |
| WORLD-423 | [ ] | 5, 6 or ... or 10, the | 5, 6, 10 or ... or 12, the |
| WORLD-424 | [ ] | 5, 6 or ... or 10, the | 5, 6, 10 or ... or 12, the |
| WORLD-425 | [ ] | 5, 6 nor ... nor 10 has | 5, 6, 10 nor ... nor 12 has |
| WORLD-426 | [ ] | 5, 6 or ... or 10 lacks | 5, 6, 10 or ... or 12 lacks |
| WORLD-427 | [ ] | 5, 6 or ... or 10 has | 5, 6, 10 or ... or 12 has |
| WORLD-429 | [ ] | 5, 6 or ... or 10, and | 5, 6, 10 or ... or 12, and |
| WORLD-499 | [ ] | neither 6 nor ... nor 10 has | neither 6, 10 nor ... nor 12 has |
| WORLD-500 | [ ] | is 6 or ... or 10 lacks | is 6, 10 or ... or 12 lacks |
| WORLD-503 | [ ] | is 6 or ... or 10, and | is 6, 10 or ... or 12, and |
| WORLD-280 | [x] | 5, 6 and ... and 10 and | 5, 6, 10 and ... and 12 and |
| WORLD-313 | [x] | 5, 6 and ... and 10. | 5, 6, 10 and ... and 12. |
| WORLD-325 | [x] | 5, 6 or ... or 10, then | 5, 6, 10 or ... or 12, then |
| WORLD-109 | [x] | 5, 6 or ... or 10 W21 ... is 6 or ... or 10 and W22 ... is 10, that | 5, 6, 10 or ... or 12, W21 ... is 6, 10 or ... or 12, W22 ... is 10 or 12 and W23 where it is 12, that |
| WORLD-113 | [x] | 5, 6 nor ... nor 10, if | 5, 6, 10 nor ... nor 12, if |
| WORLD-121 | [x] | 5, 6 nor ... nor 10, if | 5, 6, 10 nor ... nor 12, if |
| WORLD-128 | [x] | 5, 6 nor ... nor 10, if, | 5, 6, 10 nor ... nor 12, if, |
| WORLD-223 | [x] | 5, 6 nor ... nor 10, `world::check` | 5, 6, 10 nor ... nor 12, `world::check` |
| WORLD-225 | [x] | 5, 6 nor ... nor 10, when | 5, 6, 10 nor ... nor 12, when |
| WORLD-281 | [x] | 5, 6 or ... or 10 is | 5, 6, 10 or ... or 12 is |
| WORLD-282 | [x] | 5, 6 or ... or 10, the | 5, 6, 10 or ... or 12, the |
| WORLD-283 | [x] | 5, 6 or ... or 10, the | 5, 6, 10 or ... or 12, the |
| WORLD-284 | [x] | 5, 6 or ... or 10, a | 5, 6, 10 or ... or 12, a |
| WORLD-285 | [x] | 5, 6 or ... or 10, a | 5, 6, 10 or ... or 12, a |
| WORLD-286 | [x] | 5, 6 and ... and 10, `world::check` | 5, 6, 10 and ... and 12, `world::check` |
| WORLD-388 | [x] | 5, 6 or ... or 10, a | 5, 6, 10 or ... or 12, a |
| WORLD-389 | [x] | 5, 6 and ... and 10, where | 5, 6, 10 and ... and 12, where |
| WORLD-437 | [ ] | 5, 6 or ... or 10, if | 5, 6, 10 or ... or 12, if |
| WORLD-438 | [ ] | 5, 6 or ... or 10, if | 5, 6, 10 or ... or 12, if |
| WORLD-439 | [ ] | 5, 6 nor ... nor 10, `world::check` | 5, 6, 10 nor ... nor 12, `world::check` |
| WORLD-515 | [ ] | neither 6 nor ... nor 10, `world::check` | neither 6, 10 nor ... nor 12, `world::check` |
| WORLD-312 | [x] | 5, 6 and ... and 10, `world::check` | 5, 6, 10 and ... and 12, `world::check` |
| WORLD-132 | [x] | 5, 6 and ... and 10, or | 5, 6, 10 and ... and 12, or |
| WORLD-150 | [x] | 5, 6 or ... or 10, `payments` | 5, 6, 10 or ... or 12, `payments` |
| WORLD-287 | [x] | 5, 6 and ... and 10, in | 5, 6, 10 and ... and 12, in |
| WORLD-289 | [x] | 5, 6 or ... or 10, `world::mutate` | 5, 6, 10 or ... or 12, `world::mutate` |
| WORLD-445 | [ ] | 5, 6 or ... or 10, `world::mutate` | 5, 6, 10 or ... or 12, `world::mutate` |
| WORLD-364 | [x] | 5, 6 or ... or 10 base | 5, 6, 10 or ... or 12 base |
| WORLD-394 | [x] | 5, 6 or ... or 10 base | 5, 6, 10 or ... or 12 base |
| WORLD-447 | [ ] | 5, 6 or ... or 10 base | 5, 6, 10 or ... or 12 base |
| WORLD-164 | [x] | and 10) and | and 10, 13 at version 12) and |
| WORLD-191 | [x] | 5, 6 nor ... nor 10 and | 5, 6, 10 nor ... nor 12 and |
| WORLD-194 | [x] | 5, 6 or ... or 10, `payments` | 5, 6, 10 or ... or 12, `payments` |
| WORLD-539 | [ ] | than 10, an | than 10 and 12, an |
| WORLD-540 | [ ] | 10 have | 10 or 12 have |
| WORLD-541 | [ ] | 10 have | 10 or 12 have |
| WORLD-542 | [ ] | 10 in | 10 or 12 in |
| WORLD-569 | [ ] | is 10, the | is 10 or 12, the |
| WORLD-570 | [ ] | is 10, the | is 10 or 12, the |
| WORLD-571 | [ ] | is not 10 ... 10 has | is neither 10 ... 10 nor 12 has |
| WORLD-572 | [ ] | 10 lacks | 10 or 12 lacks |
| WORLD-573 | [ ] | 10 has | 10 or 12 has |
| WORLD-575 | [ ] | is 10, and | is 10 or 12, and |
| WORLD-577 | [ ] | is 10, if | is 10 or 12, if |
| WORLD-578 | [ ] | is 10, if | is 10 or 12, if |
| WORLD-579 | [ ] | is 10, if | is 10 or 12, if |
| WORLD-580 | [ ] | is not 10, `world::check` | is neither 10 nor 12, `world::check` |
| WORLD-583 | [ ] | 10 base | 10 or 12 base |

### proof/proof-specs.md

| Line | Marker | Before | After |
|---|---|---|---|
| PROOF-575 | [ ] | 5, 6 or ... or 10. | 5, 6, 10 or ... or 12. |
| PROOF-577 | [ ] | 5, 6 and ... and 10, then | 5, 6, 10 and ... and 12, then |
| PROOF-646 | [ ] | 5, 6 or ... or 10 and | 5, 6, 10 or ... or 12 and |
| PROOF-666 | [ ] | 5, 6 and ... and 10, also | 5, 6, 10 and ... and 12, also |
| PROOF-597 | [ ] | 5, 6 and ... and 10, then | 5, 6, 10 and ... and 12, then |
| PROOF-1417 | [ ] | or higher, the | or 11, the |
