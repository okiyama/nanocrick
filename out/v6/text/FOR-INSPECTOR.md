# Rules version 6, stand-in: for the inspector

Branch `cc/v6-text`, base `cc/v5` at `c73a4fde`, head `0228d4dd`, not pushed. The first round ended at `11759274`; the section *Fix round* has what changed after the inspection. Worktree `/home/julian/Projects/nanocrick-v6-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/stand-in/`. Source: `origin/claude/sk-stand-in` at `73c6fcf5`.

Read in this order: `rules/stand-in-design.md`, `rules/stand-in-examples.md` (S02, S07, S11, S20, S22, S27, S41, S46, S53 to S64, S67 to S72), `rules/stand-in-specs.md`, `decisions/stand-in.md`; then engine §3 and §5.7, world §2.8, §4, §6.1 and §8.3, proof §3, §8, §9.8, §11.2 and §13.

## Fix round

Two commits on `11759274`: `415f7e68`, and `792f11d5` with one more check in the scripts. Findings are numbered as in `out/v6/text-inspect/INSPECT.md`. No rule changed and no id was renumbered. Ids taken: `WORLD-536` to `-538`, `PROOF-1376` and `-1377`.

| # | Line or place | Before | After |
|---|---|---|---|
| 1 | `WORLD-059` `[x]` | the request's 64 payload bytes, no version | the same, versions 1 to 5. **New `WORLD-536`**: at 6 bytes `0..16` of the request and zero after them |
| 1 | `WORLD-127` `[x]`, W14 | "differs in amount or payload", no version | the same, versions 1 to 5. **New `WORLD-537`**: at 6 amount and bytes `0..16` |
| 1 | `WORLD-171` `[x]`, kind 20 | "amount and payload", no version | the same, versions 1 to 5. **New `WORLD-538`**: as `-536` |
| 1 | world design §4.4 item 3, W14, §8.3 kind 20 | the whole payload | bytes `0..16`. It says that a request of version 1 to 5 is zero after them, so the old lines keep their meaning |
| 2 | `PROOF-186` `[x]` | an approval has a flag set | that part for versions 1 to 5. **New `PROOF-1376`**: from 6 on only `response` 6 may have a flag, and only `NO_APPROVAL` |
| 2 | rules design §7, approval-life design §6, world design §2.6 and §12, proof design §8 | no flag at any version | bounded; stand-in design §9 states the rule in one paragraph. Rules design, *Clearings of a well-formed stream*, had the same thought and is reworded |
| 3 | `PROOF-397` `[x]` | "where the rules define stand-in" | **`[ ]`**: P6 over `standin` at version 6, whatever `--world` names, partition `4`, batch size 1, each group with its number. §2, §12.3 and §13.2 follow |
| 4 | `ENGINE-OPS-023`; engine design §3.3 | "late" | "below `window_base`". Rules design §5.2 had the old sense as well: "its window has closed" |
| 5 | `ENGINE-TICK-045` | no approval with `response` 6 | and no 6 in a decision log |
| 6 | `ENGINE-SETTLE-091`; engine design §4.1 | no `ADVICE` | and no clearing that is still to be posted |
| 7 | `WORLD-491` | counters exceed that limit alone | would exceed that limit, and neither of the other two, if it were counted |
| 8 | proof design §4 | no line `advices` | between `responses` and `states` |
| 9 | `PROOF-1330`; proof design §9.1 | an oracle that continues from a table | `Model::from_table`, for tests alone. **New `PROOF-1377`** says what it returns |
| 10 | `PROOF-1329` | kind `edited` | with the counts of the file |
| 11 | world specs, preamble | four places stop at 5 | at 6 |
| 12 | world design §2.8, §4.8 | `-488` to `-495`; `-496` | `-489` to `-496`; `-488` |
| 13 | `PROOF-206` | without the four parameters | with them, where `R` is 6 or higher |
| 14 | proof design §9.8, `PROOF-1366` | no row for VS3 and VS4 | a second table over the last barrier of `standin`: VS3, VS4 and the flags of finding 2. VS3 needs two fields, because VS2 reports a single one |
| 15 | proof design §9.8 | decline the repeat | drop the repeat |
| 16 | proof design §13.2 | S41, S64 and `standin-noon` | S41 and S64 |
| 17 | `WORLD-091`; proof design §2 and §8 | stop before 6 | 6; VS1 to VS6 |
| 18 | paragraph before `ENGINE-SETTLE-070`; engine design §5.1, §5.4 | kinds 3 and 4; three operators or four at 5; reserved bytes up to 5 | kind 7 from 6 on; four from 5 on; the fields and reserved bytes of AUTH at 6 |
| 19 | card-year design, retrieval dates | one summary | 2.7 to 2.9, 2.10.1.1 and 2.11.2 as a summary on 25 December; 2.2.2, 2.3 and the definition as text on 30 December |
| — | decision document | "says nothing of an advice" | "of an advice for stand-in" |
| — | fork 3, design §17 | a question | a later version can add it; it would need room for the days before, and one byte is free. The rule stays |
| — | fork 7, proof design §4, §13.2 and the table of decisions | a count | open items that somebody would have to look for. They do not fail the run |

**Closed otherwise than proposed:** nothing was refused. Beyond the proposals: `WORLD-485` now also says that the advice has the slot in its payload.

**What would have shown finding 1.** S72 has a clearing and an advice with the answer time of their request: both are dead letters, reason 11. `standin_world.py` now judges W14 and the payload of each clearing. In `standin` all 802 are zero after the issuer and none breaks W14. With the whole payload of the request all 802 are dead letters, as the inspector found. For kind 20 on 9 of the 718 possible requests the numbers are 0 and 9.

**Examples.** S67 to S72, worked by hand before either model played them; both agreed at the first run. They break the seven wrong programs and one more:

| Wrong program | Example | Invariants there |
|---|---|---|
| the reset ends the count of the request limit | S67 | VL4, VL5 |
| the reset stops at the first account; it leaves out the last | S68 | VS3, VS6 |
| the hold that a clearing releases is the clearing's amount | S69 | V1 |
| an advice writes an amount of clearing | S69 | none |
| code 5 for 7 at a request limit that is used up | S70 | none (VS5 needs a well-formed stream) |
| a clearing without an advice waits at the step that closes a day | S71 | V16 |
| a clearing may carry the answer time | S72, S42 | none |

All eight are rows of proof §11.2 and plants of `standin_check.py`. Each of the seven breaks only the example written for it, except that the advice that writes an amount breaks S72 as well. The stand-in cases are now 69 (`PROOF-1356`).

**Checks.** `examples` compares the number of values of each example with one stated in `standin_examples.py`: a missing row, a missing example or a new one fails. `facts` grew from 142 numbers and names to 1,102. New are the types and bytes of all fields in the `STANDIN` lines, the ranges, defaults and signs at the limits, what a limit of 0 does, the response codes of 29 lines, the bytes each record kind may write, the settings and sizes of `standin`, the defaults and the sample manifest, the three concerns and the order of their draws, the citations of the floor, VS3 at `START_NS`, and the kills over `standin-noon`. `lines` also asks each `STANDIN` line for "6 or higher".

The inspector's 37 plants, by his own `plants_v6.py` on a copy:

- 34 are noticed. One of them his script can no longer plant, because the citation is corrected; I planted it by hand and `facts` found it.
- One more was noticed after I extended `lines` ("6" for "6 or higher").
- **Two are noticed by nothing**: a false sentence of prose in an example, and the figure of 200 dollars by day 4, which only the manual can check.

**A check of mine that was wrong, and one that was missing.** I first judged the flags on every stream the script calls regular; the run over 1,000 seeds reported violations, because such a stream may hold a clearing after the end of its hold. The rule was right. `STANDIN-085` had not been checked on seeded streams before. `compare` now judges it wherever its condition holds: 184 streams, 95 of them with a `NO_APPROVAL`, 0 violations.

**What the scripts still do not cover.** "1,102 numbers checked" is not "the numbers of the text are checked". (After the second look: 1,139, see below.) Not covered are: sentences without a number; figures of a source; the words of a requirement line around its numbers; nearly all numbers in the new engine and proof lines and in the new world lines but `-465`, `-478`, `-479` and `-483`; and the old lines. The kill numbers of `standin-noon` are only compared between design and line, not worked out. Findings 1 and 2 were contradictions between lines, and no script of mine looks for those.

### After the second look

One commit, `0228d4dd`, on `792f11d5`. No id is new and no marker changed.

| # | Place | Change |
|---|---|---|
| 20 | proof design §13.2, row R6 | bound by version. At versions 1 to 5 the rules define no stand-in; at 6 §13.1 has the claim. What stays unclaimed is a race of answer and timer, because there is none |
| 21 | `PROOF-1346`; proof design §8 | a missing egress file is a reason to skip VS6 |

**The six plants that passed.** `standin_docs.py facts` now notices all six; I planted each again. It reads the versions and the byte ranges in `WORLD-059`, `-127`, `-171` and `-536` to `-538` with their three design places, the versions, response and flag in `PROOF-186` and `-1376` with the row in proof §8, and set, version, partition and batch size in `PROOF-397` with the row P6. They are worked out from the records of `standin`, from the versions at which the model takes an answer time, and from the flags at the end of `standin`. The partition is compared with the number of operators that the engine design states. That makes 1,139 numbers and names at 428 places; changed one at a time, 0 are not noticed. `lines` passes.

**Lines that only reading guards:** the rest of the lines of the fix round, `ENGINE-OPS-023`, `ENGINE-TICK-045`, `ENGINE-SETTLE-091`, `WORLD-091`, `-485` and `-491`, `PROOF-206`, `-1329`, `-1330`, `-1346`, `-1366` and `-1377`, and the words around the numbers in the lines above.

**`misreadings 200`, run to the end:** 56 of 56 misreadings are shown by a stream and by an example. It ran on 30 Dec, 16:11 to before 16:41, as three processes, each with a third of the list (19, 19 and 18). It ran on a copy of `792f11d5`; the models, the checks it uses and the examples are the same at `0228d4dd`.

## What was run

In copies of the worktree, Python 3, no lock, on 30 December from 13:29 on. The last suspend ended at 11:06, so no run spans one. The machine was busy (load above 20), so times mean nothing. The two models, the examples and the documents are those of the head in every run but this: while the first pass ran I changed the marks of three rows of proof §11.2, one check in `standin_docs.py` and the check of `STANDIN-085`. What these touch (`lines`, `facts`, `standin_check.py planted` and `compare`) I ran again afterwards.

| Command (in `gym/card-year/third-model/stand-in/`) | Result |
|---|---|
| `standin_check.py examples` | both models equal the hand-worked values on 72 of 72 examples, 2,006 values each, as stated |
| `standin_check.py raised` | 765 numbers of the results raised by one, one at a time: 0 not noticed |
| `standin_check.py misreadings 200` | 56 of 56 planted misreadings show on a stream and break at least one example. 12 pass every invariant over their example; 2 more, the wrong codes, are found by VS5 alone and only on well-formed streams |
| `standin_check.py compare 1000` | 0 differences, 0 violated invariants; 259,965 records, 32,712 barriers, 65,424 restarts (both models, every barrier). Run as three ranges of seeds, 0 to 335, 336 to 667 and 668 to 999. 1,423 barriers have a counter above 0, 8,071 an approval that waits. Streams at versions 1 to 6: 7, 7, 6, 10, 20, 950. The 950 without advices and answer times give one table at versions 5 and 6 but for `network_next`. Lost, repeated and late advices: 126 streams each |
| `standin_check.py planted` | 10 of 10 planted images give only what is wanted |
| `standin_check.py vectors` | 100 vectors, unchanged, 0 differences: 95 at version 6, 5 below; 44 with a code 6, 79 with a 7, 81 with an advice |
| `standin_world.py` | `limits` at version 5 is byte for byte the stream of version 5's generator. `standin` is unchanged: 4,349 records, SHA-256 `8f1fdab0…9215b`, 1,530 requests, 262 late, 207 approved and 55 declined by the network, 199 advices and 8 beyond the range. Each limit refuses alone at least once (number 30, amount 8, **sum 1**). Clearings as in *Fix round*. The kinds 54 to 64 act as world §8.3 says |
| `standin_docs.py lines` | 2,777 lines, 264 new: ids unique, every cited id exists, every new id cited by a design document, one "shall" each, all `[ ]`, no network named in a specs file |
| `standin_docs.py facts` | 1,139 numbers and names at 428 places agree (at `0228d4dd`); each of the 56 misreadings has a row in proof §11.2 with an example that breaks |
| `standin_docs.py planted` | the 1,102 changed one at a time: 0 not noticed |
| version 4 `check.py examples`, version 5 `limit_check.py examples` | 34 of 34 and 49 of 49, both models |

By scripts not in the repository: The 56 misreadings differ from the right model at a barrier or in a sink over the example named, with the CHECKPOINTs that `PROOF-1356` asks for. The 12 mutants marked "the invariant checker misses it" violate nothing over their example and differ from the right model there (`PROOF-1351`). The 69 stand-in cases with the CHECKPOINTs of `PROOF-1356` violate no invariant and end as without them. In the first round VS5 found both wrong codes on 32 of 32 and 60 of 60 well-formed streams they change; not repeated.

**Rust: not run by me**, in either round. By the coordinator the inspector ran it; his page did not have the result when I read it. Two test files read a design document, not one as this page said: `tests/proof-errors.rs:164` reads the table of proof §6.6, which is byte for byte the base's, and `tests/proof-core/versions.rs:606` reads the lines of the world specs that name scale `release`, two before and two now. No `.rs`, `.toml`, `README.md` or `BREAKS.md` differs from the base.

## The conditions of ruling 2.3

| Condition | Where |
|---|---|
| World lines before a generator | `WORLD-465` to `-538`: answer times and silences §2.8, §4; advice edits, kinds 54 to 64, §8.3 |
| "Both answered" named as excluded, never attacked | rules design §10; decision, *What is given up*; proof §13.2; the parent, below the landing order |
| The seven manifest lines covered by a model | `standin_world.py` writes and reads them; example S66; `WORLD-497` to `-506`. The seven are the four run parameters and the three counts; six generator settings come on top, so thirteen lines |
| What no check can see | rules design §10, first paragraph, and what the suites must do: `standin-noon`, S41 and S64 killed, floors `PROOF-1330`, `-1337`, `-1369` |

## Claims to check

1. **Order of the tests** (design §5.1): no route, in time, overtaken, limits. Codes 3, 5 and 2 are the issuer's and exist only for a request in time.
2. **A late request on an account with a request limit** is counted, and the network's answer stands (S53, S54; `STANDIN-043` to `-045`).
3. **A repeat of a request from before the limit** is counted by the limit and changes nothing else (S56, `STANDIN-051`). The source's line said that no byte of the AUTH slot changes, which contradicts `LIMIT-020`.
4. **An approval that is never advised** stays `PENDING` past the day its hold would have ended (S59); an advice after that day gives a whole term (S60).
5. **Versions 5 and 6** differ in `network_next` alone when nothing is late and no advice occurs (`STANDIN-009`).
6. **The invariants miss twelve wrong programs** (proof §11.2). They are stated, not repaired.
7. **`standin-noon` is a weak test of the counters**: 34 of 151 barriers have one above 0, and on 2 a later answer depends. Proof §3 says so and rests the claim on S41 and S64.
8. **`card.network` writes no APPROVAL byte** (`PROOF-1364`). The engine's ownership check cannot see it.
9. **No chain, mask or partition changes** against version 5.

## Changed against the source, and why

- It stands on version 5. The source called itself version 4 and knew no expiry, no `payments_owed` and no request limit. Section 7 of the design and S53 to S64 are new.
- Numbers of the rulings: version 6, kind 7, codes 6 and 7, bit 2 of `legs`, HR-S1 to HR-S16. The facet `STANDIN` is kept, because no id of the tree uses it.
- The models are new on top of version 5's two. `standin_a` follows the lines; `standin_b` puts version 5 inside a network that may answer first, with one 56-bit number for its state.
- The decision document is a decision, no longer a draft with questions. The advice repaired daily, the copy of the issuer's figures and an operator of its own stay as rejected options.
- Engine, world and proof text is written on the present leaves.
- The sentence that no text of the rule book could be opened is gone.

### What reading the card-network manual changed

Transaction Processing Rules, 9 June 2026, SHA-256 `bba82793…10fa`. Rules 2.2.2 and 2.3 (global, United States Region; other regions only looked through) and the definition of the service, as text. Everything else on the network rules is a summary and graded so.

| Statement of the source | Result |
|---|---|
| The issuer answers for what stand-in approves | confirmed (2.2.2) |
| Credit programmes must use it, with parameters at or above the defaults | confirmed (2.2.2, global and U.S.) |
| A late response goes to stand-in | confirmed, and more exact: or to another provider the issuer names (2.3) |
| Card checks also run in stand-in | confirmed (2.2.2); version 6 has none |
| One cause, a late answer | corrected: the definition has three (unavailable, not deliverable, too late). Version 6 treats them as one and says so |
| Limits are per day | supported: "accumulative limits" are daily. The printed ones run over up to four days, which version 6 does not model |
| A timer value | **not in the text**; it is in a table of another guide |
| Values for a U.S. credit card | **not in the text**. The printed U.S. figures are for debit; the credit defaults are in a form the manual does not print |
| An advice, its fields, its loss | **not in the text** of the rules read |

No value rests on the manual. All four stay house values. Rules 2.7 and 2.8, which version 4 cites, were not read as text here and keep their grade.

## Numbers taken

`RULES-STANDIN` 001 to 091; `ENGINE-OPS` 079 to 099; `ENGINE-TICK` 039 to 045; `ENGINE-SETTLE` 089 to 092; `ENGINE-RUN` 228 to 234; `WORLD` 465 to 538; `PROOF` 1318 to 1377. `cc/v7-text` uses many of these for other lines (the inspector counted 98); version 7 moves, version 6 keeps its numbers. World property W21, draw concerns 14 to 16, mutation kinds 54 to 64. Defective subject D37, self-check X19. No number in `BREAKS.md`: no break was found.

**Bytes given back.** The base held `32..40` of AUTH and of APPROVAL for stand-in (`rules-design.md` §12). Version 6 uses AUTH `32..39` and nothing of APPROVAL but bit 2 of `legs`. The row is gone from §12, so **APPROVAL `32..40`, with `32..36` in it, is free again and unused by version 6**. It is written by nobody and must be zero (`INV-013`), and the text hands it to no other use. APPROVAL byte 51 is untouched as well; §12 holds it for reversal and clearing in parts, as in the base. In the tables that both models leave after 200 streams and the 63 examples (22,076 approval slots each) bytes 32 to 35 and byte 51 are 0.

## Forks taken, for Julian

Each with the reading that is cheaper to reverse, which is also my recommendation.

1. **A year cannot change from version 5 to 6** (design §12). At a barrier of a version 5 run `network_next` is 0 and the issuer's `window_next` is not, so VS1 fails from the start. A manifest that names 6 runs at 6 throughout; `--apply-rules 6` on it is accepted and changes nothing, any other value is refused, and so is 6 on another manifest. The alternative is a rule that starts the network's number in the middle of a year: it could be added later as a version of its own.
2. **The timer is 2 seconds.** The one published figure known is another network's reported 10 seconds, from a summary. The value is a parameter, so nothing depends on it.
3. **Limits do not accumulate over the days of an outage.** The printed debit limits do. AUTH has one free byte beside the counters, so adding it is a new version and not a setting; design §17 says so. In a four-day outage one account can be approved 2,000 dollars, 500 a day.
4. **Six settings of the generator stand in the manifest as well** (usual and slow answer, silence, delay of the advice). The alternative is constants, which nobody could vary.
5. **The set `standin`** is its own small world of eleven weeks. `limits` at version 6 uses the network's limits up almost never.
6. **The matrix runs 25 more cells in the merge gate** (`PROOF-1338`), although version 6 changes no chain. If the gate is too slow, this is the first line to move to `release`.
7. **An approval without its advice is counted in the output of `run`** (line `advices`) and does not fail the run. These are open items that an issuer would have somebody chase, the old ones first. The program cannot tell a lost advice from one that is on its way.

## Existing lines changed

129 lines, one marker (`PROOF-397`, `[x]` to `[ ]`), none lost; before and after at the end of this page. Most are lists of versions that now end with 6. They keep `[x]` where they had it, by the marker rule in the headers of the specs files. Lines that are untrue at 6 end at 5 and have a counterpart: 23 in the rules, 10 in the engine (`SETTLE-086` ends "is 3, 4 or 5"), `WORLD-059`, `-127` and `-171`, `PROOF-1197` for V28 and the flag part of `PROOF-186`.

The inspector found that `cc/v5`, `cc/v5-world` and `cc/v3` change markers of some of these lines. A merge takes this branch's text with the other branch's marker, except for `PROOF-397`.

Two examples files: X2 of `approval-life-examples.md` now has 7 as the unknown version. The headers of `rules-specs.md` and the tables of `card-year-design.md` name version 6.

## For the builders

These Rust tests take 6 as an unknown version (found by a search for the number, so perhaps not all): `src/world/mutate/tests/payments.rs:201`, `src/world/mutate/tests.rs:225`, `tests/world-params/pay.rs:223` and `:596`, `oracle/tests/payments.rs:154`, `oracle/tests/approval_life.rs:1599`, `oracle/tests/late_fee.rs:1165`, `oracle/src/state_tests.rs:859`. The inspector found two more here, `tests/world-params/pay.rs:173` and `oracle/tests/approval_life.rs:1522`, and lists those of the version 5 branches. Tests that take kind 7 as unknown were not searched.

From the findings: `src/world/check.rs:406` compares whole payloads for W14 and has to follow `WORLD-537`; the generator and the mutation of kind 20 have to cut the payload at version 6 (`WORLD-536`, `-538`); `src/proof/measure/section.rs:299` prints "the rules define no stand-in" and has to measure P6 (`PROOF-397`); the invariant checker has to follow `PROOF-1376`. An oracle built from the examples should be run on `vectors.json` as well.

## Not verified

- No Rust was written, and no line of version 6 was tested against a program. The models were not compared with the Rust oracle.
- The digest of `standin` (`8f1fdab0…9215b`) comes from the Python generator alone.
- `WORLD-491` rests on one request in `standin` that the sum alone refuses. Another generator version may lose it.
- `PROOF-1331` (the floor of `hostile-standin`) and `-1337` (the floor of the kills) were not computed; the first needs the Rust draw of targets, the second real kills.
- Run times of the new suites.
- Both models, the examples and the checks come from one author. Their agreement is weaker evidence than two strangers would give.
- Prose that `standin_docs.py` does not read was checked by reading only, and I read the world and proof leaves for contradictions mainly at lines that name a version, a kind, a response code or an invariant.
- The project declares no capability of this model for LID. Julian should look himself at three things: whether area 4 as built here serves his aim although the race is excluded; whether the forks above hide a decision of his; and whether each option of `decisions/stand-in.md` deserved its place.

## The changed lines, before and after

"..." separates the places of one line; a word of context is given on each side.

### rules/rules-specs.md

| Line | Before | After |
|---|---|---|
| RULES-WIRE-124 | 3, 4 and ... and 5, then | 3, 4, 5 and ... and 6, then |
| RULES-WIRE-013 | 3, 4 or ... or 5), in | 3, 4, 5 or ... or 6), in |
| RULES-WIRE-020 | higher) as | higher) and an `ADVICE` (`category_code` 7, which exists where `R` is 6 or higher) as |
| RULES-WIRE-040 | The card | Where the run parameter `R` is 5 or lower, the card |
| RULES-WIRE-082 | If a | Where the run parameter `R` is 5 or lower, if a |
| RULES-WIRE-096 | The card | Where the run parameter `R` is 5 or lower, the card |
| RULES-WIRE-110 | The card | Where the run parameter `R` is 5 or lower, the card |
| RULES-SETTLE-026 | When the | Where the run parameter `R` is 5 or lower, when the |
| RULES-SETTLE-027 | When the | Where the run parameter `R` is 5 or lower, when the |
| RULES-INV-008 | When a | Where the run parameter `R` is 5 or lower, when a |
| RULES-INV-010 | When a | Where the run parameter `R` is 5 or lower, when a |
| RULES-INV-013 | 5 or | 5 or higher and its bytes 32 to 38 where it is 6 or |
| RULES-INV-016 | When a | Where the run parameter `R` is 5 or lower, when a |
| RULES-INV-017 | When a | Where the run parameter `R` is 5 or lower, when a |

### rules/approval-life-specs.md

| Line | Before | After |
|---|---|---|
| RULES-LIFE-027 | or higher, when | or 5, when |
| RULES-LIFE-031 | or higher, when | or 5, when |
| RULES-LIFE-034 | or higher, when | or 5, when |
| RULES-LIFE-037 | or higher, where | or 5, where |

### rules/mid-year-rule-specs.md

| Line | Before | After |
|---|---|---|
| RULES-LIMIT-006 | is 5 or higher, if | is 5, if |
| RULES-LIMIT-012 | is 5 or higher, the | is 5, the |
| RULES-LIMIT-013 | is 5 or higher, the | is 5, the |
| RULES-LIMIT-014 | is 5 or higher, when | is 5, when |
| RULES-LIMIT-032 | is 5 or higher, when | is 5, when |
| RULES-LIMIT-036 | is 5 or higher, when | is 5, when |
| RULES-LIMIT-037 | is 5 or higher, when | is 5, when |
| RULES-LIMIT-042 | is 5 or higher, when | is 5, when |
| RULES-LIMIT-047 | 5` on ... with `R = 5`, for | 5` or higher on ... with that `R`, for |
| RULES-LIMIT-048 | is 5 or higher, when | is 5, when |

### engine/engine-specs.md

| Line | Before | After |
|---|---|---|
| ENGINE-OPS-010 | When an | Where `R` is 5 or lower, when an |
| ENGINE-OPS-014 | When a | Where `R` is 5 or lower, when a |
| ENGINE-OPS-015 | The value | Where `R` is 5 or lower, the value |
| ENGINE-OPS-018 | When `card.issuer` | Where `R` is 5 or lower, when `card.issuer` |
| ENGINE-OPS-023 | repeated, late or | repeated, below `window_base` or |
| ENGINE-OPS-069 | is 5 or higher, when | is 5, when |
| ENGINE-OPS-071 | is 5 or higher, `card.network` | is 5, `card.network` |
| ENGINE-OPS-077 | is 5 or higher, `card.edge` | is 5, `card.edge` |
| ENGINE-TICK-036 | is 5 or higher, `Settlement` | is 5, `Settlement` |
| ENGINE-TICK-038 | is 5 or higher, when | is 5, when |
| ENGINE-SETTLE-086 | is 3 or ... or higher, an | is 3, 4 or ... or 5, an |
| ENGINE-RUN-144 | 3, 4 or ... or 5, `Options::apply_version` | 3, 4, 5 or ... or 6, `Options::apply_version` |
| ENGINE-RUN-145 | 3, 4 and ... and 5, then | 3, 4, 5 and ... and 6, then |
| ENGINE-RUN-146 | 3, 4 and ... and 5, then | 3, 4, 5 and ... and 6, then |
| ENGINE-RUN-148 | 3, 4 and ... and 5, then | 3, 4, 5 and ... and 6, then |
| ENGINE-RUN-004 | `HOLD_DAYS`, `C` | `HOLD_DAYS`, the four parameters of stand-in, `C` |
| ENGINE-RUN-036 | 3, 4 and ... and 5, then | 3, 4, 5 and ... and 6, then |

### world/world-specs.md

| Line | Before | After |
|---|---|---|
| WORLD-005 | §2.5, §2.6 or ... or §2.7 the | §2.5, §2.6, §2.7 or ... or §2.8 the |
| WORLD-243 | 3, 4 and ... and 5, then | 3, 4, 5 and ... and 6, then |
| WORLD-244 | 3, 4 and ... and 5, an | 3, 4, 5 and ... and 6, an |
| WORLD-303 | 3, 4 or ... or 5, and ... 3, 4 or ... or 5, and ... is 4 or ... or 5, and | 3, 4, 5 or ... or 6, and ... 3, 4, 5 or ... or 6, and ... is 4, 5 or ... or 6, and |
| WORLD-304 | above 5 and | above 6 and |
| WORLD-305 | 3, 4 and ... and 5, then | 3, 4, 5 and ... and 6, then |
| WORLD-344 | 3, 4 and ... and 5, an | 3, 4, 5 and ... and 6, an |
| WORLD-345 | 3, 4 or ... or 5 parameters | 3, 4, 5 or ... or 6 parameters |
| WORLD-346 | 3, 4 or ... or 5 parameters | 3, 4, 5 or ... or 6 parameters |
| WORLD-374 | than 4 and ... and 5, an | than 4, 5 and ... and 6, an |
| WORLD-375 | version 4 or ... or 5 parameters | version 4, 5 or ... or 6 parameters |
| WORLD-376 | version 4 or ... or 5 parameters | version 4, 5 or ... or 6 parameters |
| WORLD-377 | version 4 or ... or 5 parameters | version 4, 5 or ... or 6 parameters |
| WORLD-409 | than 5, an | than 5 and 6, an |
| WORLD-410 | 5 have | 5 or 6 have |
| WORLD-411 | 5 have | 5 or 6 have |
| WORLD-412 | 5 whose | 5 or 6 whose |
| WORLD-059 | `world::generate` | Where the rules version is 1, 2, 3, 4 or 5, `world::generate` |
| WORLD-085 | 3, 4 or ... or 5), or | 3, 4, 5 or ... or 6), or |
| WORLD-088 | 3, 4 or ... or 5, and | 3, 4, 5 or ... or 6, and |
| WORLD-091 | to 5 with | to 6 with |
| WORLD-216 | §2.5, §2.6 or ... or §2.7, or | §2.5, §2.6, §2.7 or ... or §2.8, or |
| WORLD-273 | 3, 4 or ... or 5, the | 3, 4, 5 or ... or 6, the |
| WORLD-276 | 3, 4 or ... or 5, the | 3, 4, 5 or ... or 6, the |
| WORLD-278 | 3, 4 and ... and 5 has | 3, 4, 5 and ... and 6 has |
| WORLD-279 | 3, 4 or ... or 5 lacks | 3, 4, 5 or ... or 6 lacks |
| WORLD-358 | 3, 4 or ... or 5, the | 3, 4, 5 or ... or 6, the |
| WORLD-359 | 3, 4 and ... and 5 has | 3, 4, 5 and ... and 6 has |
| WORLD-360 | 3, 4 or ... or 5 lacks | 3, 4, 5 or ... or 6 lacks |
| WORLD-361 | 3, 4 or ... or 5 manifest | 3, 4, 5 or ... or 6 manifest |
| WORLD-381 | is 4 or ... or 5, the | is 4, 5 or ... or 6, the |
| WORLD-382 | is 4 or ... or 5, the | is 4, 5 or ... or 6, the |
| WORLD-383 | is neither 4 nor 5 ... 5 has | is none of 4, 5 ... 5 and 6 has |
| WORLD-384 | is 4 or ... or 5 lacks | is 4, 5 or ... or 6 lacks |
| WORLD-385 | version 4 or ... or 5 manifest | version 4, 5 or ... or 6 manifest |
| WORLD-423 | is 5, the | is 5 or 6, the |
| WORLD-424 | is 5, the | is 5 or 6, the |
| WORLD-425 | is not 5 ... 5 has | is neither 5 ... 5 nor 6 has |
| WORLD-426 | 5 lacks | 5 or 6 lacks |
| WORLD-427 | 5 has | 5 or 6 has |
| WORLD-429 | is 5, and | is 5 or 6, and |
| WORLD-280 | 3, 4 and ... and 5 and | 3, 4, 5 and ... and 6 and |
| WORLD-313 | 3, 4 and ... and 5. | 3, 4, 5 and ... and 6. |
| WORLD-325 | 3, 4 or ... or 5, then | 3, 4, 5 or ... or 6, then |
| WORLD-109 | is 5, that | is 5 or 6 and W21 where it is 6, that |
| WORLD-113 | is not 5, if | is neither 5 nor 6, if |
| WORLD-121 | is not 5, if | is neither 5 nor 6, if |
| WORLD-127 | If the | Where the manifest's rules version is 1, 2, 3, 4 or 5, if the |
| WORLD-128 | is not 5, if, | is neither 5 nor 6, if, |
| WORLD-223 | is not 5, `world::check` | is neither 5 nor 6, `world::check` |
| WORLD-225 | is not 5, when | is neither 5 nor 6, when |
| WORLD-281 | 3, 4 or ... or 5 is | 3, 4, 5 or ... or 6 is |
| WORLD-282 | 3, 4 or ... or 5, the | 3, 4, 5 or ... or 6, the |
| WORLD-283 | 3, 4 or ... or 5, the | 3, 4, 5 or ... or 6, the |
| WORLD-284 | 3, 4 or ... or 5, a | 3, 4, 5 or ... or 6, a |
| WORLD-285 | 3, 4 or ... or 5, a | 3, 4, 5 or ... or 6, a |
| WORLD-286 | 3, 4 and ... and 5, `world::check` | 3, 4, 5 and ... and 6, `world::check` |
| WORLD-388 | version 4 or ... or 5, a | version 4, 5 or ... or 6, a |
| WORLD-389 | is neither 4 nor 5, where | is none of 4, 5 and 6, where |
| WORLD-437 | is 5, if | is 5 or 6, if |
| WORLD-438 | is 5, if | is 5 or 6, if |
| WORLD-439 | is not 5, `world::check` | is neither 5 nor 6, `world::check` |
| WORLD-312 | 3, 4 and ... and 5, `world::check` | 3, 4, 5 and ... and 6, `world::check` |
| WORLD-132 | 3, 4 and ... and 5, or | 3, 4, 5 and ... and 6, or |
| WORLD-150 | 3, 4 or ... or 5, `payments` | 3, 4, 5 or ... or 6, `payments` |
| WORLD-287 | but 5, in | but 5 and 6, in |
| WORLD-289 | 3, 4 or ... or 5, `world::mutate` | 3, 4, 5 or ... or 6, `world::mutate` |
| WORLD-445 | version 5, `world::mutate` | version 5 or 6, `world::mutate` |
| WORLD-364 | 3, 4 or ... or 5 base | 3, 4, 5 or ... or 6 base |
| WORLD-394 | version 4 or ... or 5 base | version 4, 5 or ... or 6 base |
| WORLD-447 | 5 base | 5 or 6 base |
| WORLD-164 | version 5) and | version 5, 8 at version 6) and |
| WORLD-171 | When applying | Where the base stream has rules version 1, 2, 3, 4 or 5, when applying |
| WORLD-191 | is not 5 ... 5 and | is neither 5 ... 5 nor 6 and |
| WORLD-194 | 3, 4 or ... or 5, `payments` | 3, 4, 5 or ... or 6, `payments` |

### proof/proof-specs.md

| Line | Before | After |
|---|---|---|
| PROOF-575 | 3, 4 or ... or 5. | 3, 4, 5 or ... or 6. |
| PROOF-577 | 3, 4 and ... and 5, then | 3, 4, 5 and ... and 6, then |
| PROOF-646 | 3, 4 or ... or 5 and | 3, 4, 5 or ... or 6 and |
| PROOF-666 | 3, 4 and ... and 5, also | 3, 4, 5 and ... and 6, also |
| PROOF-186 | 0, or ... or when | 0, or, where the rules version of the manifest is 1, 2, 3, 4 or ... or 5, when |
| PROOF-206 | higher, `HOLD_DAYS`, it | higher, `HOLD_DAYS` and, where `R` is 6 or higher, `STANDIN_TIMER_MS`, `STANDIN_MAX_AMOUNT`, `STANDIN_DAY_SUM` and `STANDIN_DAY_COUNT`, it |
| PROOF-597 | 3, 4 and ... and 5, then | 3, 4, 5 and ... and 6, then |
| PROOF-397 | Where the rules define stand-in, `card-year ... measure` shall ... as P6 the ... of stand-in decisions ... decisions beside ... of issuer decisions. | When `card-year ... measure` runs, it shall ... as P6, whatever `--world` names, the ... of the decisions ... decisions on the late requests of the parameter set `standin` at rules version 6 beside ... of the decisions on its requests in time, each with the number of requests, taken without files in the partition `4` at batch size 1. |
| PROOF-1197 | V27 and V28 | V27 and, where that version is 4 or 5, V28 |
