## What was run

Python 3, in the worktree, no lock, 30 December, all after the last suspend (15:12). Results are of the committed files unless a row says otherwise.

@RUNS@

**Rust: not run**, as the brief says. No `.rs`, `.toml`, `README.md`, `RESULTS.md` or `BREAKS.md` differs from the base. By search, two tests read a document I changed: `tests/proof-errors.rs:164` (the table of defective subjects of proof §6.6) and `tests/proof-core/versions.rs:606` (world lines that name the scale `release`). Neither text is in my diff. Please run `proof-core` and `proof-errors`.

## Claims to check

1. **One order of the tests** (design §5.2). In time: route 4, number 9, open 3, presentation 8, request limit 5, controls 10, funds 2. Late: route 4, token 9, presentation 8, virtual card 7, overtaken and limits 7. T29 has every pair; `tokens_docs.py` works both tables out from a model.
2. **Only a logged code 1 lowers `card_left`** and ends a single use; nothing gives it back (`TOKEN-050` to `-054`; T10 to T23).
3. **Beyond the log** a request uses nothing (T18). The draft was silent.
4. **A stream without numbers** gives the same bytes at 10 and 12 (`TOKEN-004`).
5. **The state of a word only rises**, whatever the order of the records (T05, T06). An end before the issue loses the number for the year.
6. **No date on a request ends a number** (T31, T32): item 235 is stated as a price.
7. **The network reads two token words and never the issuer's bytes** (`OPS-137`), so a late virtual card gets 7 whether it is good or not (T25).
8. **Eleven bounded lines of `engine-specs.md` have counterparts** in the table before `OPS-123`; `TICK-039`, `-043` and `-045` are easy to miss, since they say "no other byte".
9. **T1.** I searched the tree for every sentence that could be read as a token being swapped for a card number and found none outside my files. `card-year-design.md` said "an account is its number"; it says "its slot" now.

## What no check sees

Design §9: a number that is left out; which number an approval came under; two legs that disagree; a `CREDENTIAL` that is lost or late; who sent it; the use of a claimed number by a stranger; the month of a step that did not come; one false TICK that ends everything.

@SILENT@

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

`RULES-TOKEN` 001 to 079; `ENGINE-OPS` 123 to 139; `ENGINE-TICK` 047, 048; `ENGINE-SETTLE` 094; `ENGINE-RUN` 240 to 244; `WORLD` 602 to 644; `PROOF` 1434 to 1479. World property W23, draw concerns 20 and 21, mutation kinds 76 to 84. Defective subject D39, claim T1. House rules HR-T1 to HR-T15. From the allotment: rules version 12, record kind 12, response codes 9 and 10, AUTH `48..64`, `secondary_value` on `AUTH_DECIDE`, `AUTH_RECORD` and `CREDENTIAL`, VT1 to VT7. No slot kind, no run parameter. Untouched: bit 7 of APPROVAL byte `1`, AUTH `39` and `46..48`, payload `22..24` and from 32 on of an authorization leg. No number in `BREAKS.md`: no break was found.

## Meeting the neighbours

Branches as they stood on 30 December. Every one conflicts with mine in the shared documents, and the ids overlap, as they do with version 10:

| Branch | Highest ids | What to settle |
|---|---|---|
| `cc/v6-text` `0228d4dd` | WORLD 538, PROOF 1377 | nothing with mine; version 10's first numbers |
| `cc/v7-text` `8836746e`, `cc/v9-text` `2c7aedc8`, `cc/v13-text` `ccd471e2` | WORLD 548, SETTLE 094, RUN 235 | `SETTLE-094` is mine too |
| `cc/v8-text` `0b46ff5a` | WORLD 603, TICK 052, SETTLE 097 | WORLD 602, 603, TICK 047, 048, SETTLE 094 |
| `cc/v11-text` `259f6b80` | WORLD 628, PROOF 1460, TICK 058, SETTLE 099, RUN 246 | those and WORLD to 628, PROOF 1434 to 1460, RUN 240 to 244. Mutation kinds, draw concerns and W numbers have to be looked at as well |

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
2. **The card's own number cannot be ended or issued again.** Case: a card is lost, a stranger types its number for 80.00: approved, as in version 10. The other reading needs a word on the account, and AUTH is full. *To reverse:* a slot, and a test on every request without a number.
3. **A record without a number is a request by the card itself.** Case: a virtual card with 50.00 left; its holder's account is read off the number and 500.00 is asked for without it: approved (T34). The other reading, every authorization must carry a number, closes this and makes every stream of versions 1 to 10 malformed. *To reverse:* `TOKEN-008`, class 0 allowed, the generator.
4. **A virtual card and a late issuer: code 7.** Case: 20.00 by a good virtual card with an issuer that is silent: declined with 7, as is 200.01 by the card itself above the network's limit. The codes do not tell the two apart. The page says that the cause can be read from the approval's place and the stand-in mark; it cannot, because the approval keeps no number. The stream tells. *To reverse:* one of the codes 11 to 14, which belong to others.
5. **What was approved is gone** (T4, ruled). Case: limit 100.00, approval 100.00 at a petrol pump, charge 40.00: 0 left. *To reverse:* a mark on the approval.
6. **The limit of a virtual card binds approvals, not charges.** Case: approval 100.00, clearing 250.00: 250.00 is posted (T23). *To reverse:* a number on the clearing.
7. **Virtual cards by keyed, on file and online only.** "Keyed" may be too much.
8. **The number before the open account and before the presentation.** Money is the same; the code differs.
9. **A number with a wrong digit is a dead letter and gets no answer.** A real network declines. *To reverse:* cheap in the rules, but one more reason for code 9.
10. **A token in a merchant's file carries no keyed value.** Case: a stranger with the number asks for 30.00 as that merchant: approved, as claimed. A value there would change version 10's table. **The one I would ask a specialist about first.**
11. **No year changes into version 12 or out of it.** 10 to 12 could be defined; nothing would judge it.
12. **Refused numbers count toward the request limit** (T28), as refused presentations do.

## For the builders

- `src/wire/consts.rs:6`: `RULES_VERSIONS` is a range up to 4. With 10 and 12 it is a list; `src/run/inputs.rs:55` prints it as a range, and `src/wire/plan.rs:245` compares with it as one.
- `src/ops/network.rs:11`, `src/ops/issuer.rs`: `OWNED_SLOT_BYTES` is one constant; from 12 on it depends on the run constants.
- `tests/ops/declarations.rs`: holds the masks; true to version 11.
- `src/world/request.rs`: the array of kinds and the match by version.
- `card.issuer` receives a `CREDENTIAL` of class 1 and 2 too and drops it without a write.

## Not verified

- No Rust was written, and no line of version 12 was tested against a program.
- `PROOF-1451` (requests refused for a number that would be approved without one) was not counted over the streams of the suites. The floor of `credentialed` counts those within the credit.
- The digest of `credentialed` (`@SHA@`) comes from the Python generator alone, and changes with the numbers of the draw concerns.
- What `hostile-credentialed` holds needs the Rust draw of targets.
- Both models, the examples and the checks come from one author. T36, T37 and T40 were worked by hand first; in T40 my own sum of `card_word` was wrong and the models found it.
- Prose that `tokens_docs.py` does not read was checked by reading only.
- I looked for contradictions in lines of versions 1 to 10 where they name a version, AUTH bytes, `secondary_value`, a response code, a mask, a record kind or say "no other".

## The changed lines, before and after

143 lines, no marker changed, none lost. "..." separates the places of one line; a word of context is given on each side.
