# Rules version 6, stand-in: for the inspector

Branch `cc/v6-text`, base `cc/v5` at `c73a4fde`, head `11759274`, not pushed. Worktree `/home/julian/Projects/nanocrick-v6-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/stand-in/`. Source: `origin/claude/sk-stand-in` at `73c6fcf5`.

Read in this order: `rules/stand-in-design.md`, `rules/stand-in-examples.md` (S02, S07, S11, S20, S22, S27, S41, S46, S53 to S64), `rules/stand-in-specs.md`, `decisions/stand-in.md`; then engine §3 and §5.7, world §2.8, §4, §6.1 and §8.3, proof §3, §8, §9.8, §11.2 and §13.

## What was run

Python 3, in the worktree, no lock, on 30 December from 11:45 on. The laptop was last suspended until 11:06 (`journalctl -k`), so no run spans a suspend. The two models, the streams and the examples are as committed in `bca21816`; later commits change the checks and the documents.

| Command (in `gym/card-year/third-model/stand-in/`) | Result |
|---|---|
| `standin_check.py examples` | both models equal the hand-worked values on 66 of 66 examples, 1,792 values each |
| `standin_check.py raised` | 677 numbers of the results raised by one, one at a time: 0 not noticed |
| `standin_check.py misreadings 200` | 48 of 48 planted misreadings show on a stream and break at least one example. 9 pass every invariant; 2 more pass on streams that are not well formed |
| `standin_check.py compare 1000` | 0 differences, 0 violated invariants; 259,965 records, 32,712 barriers, 65,424 restarts (both models, every barrier). 1,423 barriers have a counter above 0, 8,071 an approval that waits. Streams at versions 1 to 6: 7, 7, 6, 10, 20, 950. The 950 without advices and answer times give one table at versions 5 and 6 but for `network_next`. Lost, repeated and late advices: 126 streams each |
| `standin_check.py planted` | 7 of 7 planted images give only the invariant wanted |
| `standin_check.py vectors` | 100 vectors, 0 differences: 95 at version 6, 5 below; 44 with a code 6, 79 with a 7, 81 with an advice |
| `standin_world.py` | `limits` at version 5 is byte for byte the stream of version 5's generator. `standin`: 4,349 records, 1,530 requests, 262 late, 207 approved and 55 declined by the network, 199 advices and 8 beyond the range. Each of the three limits refuses alone at least once (number 30, amount 8, **sum 1**). The kinds 54 to 64 act as world §8.3 says, on 8 targets each |
| `standin_docs.py lines` | 2,772 lines, 259 new: ids unique, every cited id exists, every new id cited by a design document, one "shall" each, all `[ ]`, no network named in a specs file |
| `standin_docs.py facts` | 142 numbers and names in prose and tables, worked out from code and runs, agree; each of the 48 mutant rows of proof §11.2 names an example that breaks |
| `standin_docs.py planted` | the 142 changed one at a time: 0 not noticed |
| version 4 `check.py examples`, version 5 `limit_check.py examples` | 34 of 34 and 49 of 49, both models |

By scripts not in the repository: the 48 mutants differ from the right model at a barrier or in a sink over the example named, with the CHECKPOINTs that `PROOF-1356` asks for; the 9 marked "the invariant checker misses it" violate nothing there (`PROOF-1351`); the 63 stand-in cases with these CHECKPOINTs violate no invariant and end as without them; VS5 finds both wrong codes on 32 of 32 and 60 of 60 well-formed streams they change.

**Rust: not run.** `proof-core` and `proof-errors` were built at `bd598c66` and queued behind the machine lock; I withdrew the run after about ten minutes, with five others ahead. A search of the test sources found one that reads a design document, `tests/proof-errors.rs:164`, and it reads a table of proof §6.6. That section is byte for byte the base's, and no `.rs`, `.toml`, `README.md` or `BREAKS.md` differs from the base. So nothing is claimed as passed here; the next lane that runs the gate will see it.

## The conditions of ruling 2.3

| Condition | Where |
|---|---|
| World lines before a generator | `WORLD-465` to `-535`: answer times and silences §2.8, §4; advice edits, kinds 54 to 64, §8.3 |
| "Both answered" named as excluded, never attacked | rules design §10; decision, *What is given up*; proof §13.2; the parent, below the landing order |
| The seven manifest lines covered by a model | `standin_world.py` writes and reads them; example S66; `WORLD-497` to `-506`. The seven are the four run parameters and the three counts; six generator settings come on top, so thirteen lines |
| What no check can see | rules design §10, first paragraph, and what the suites must do: `standin-noon`, S41 and S64 killed, floors `PROOF-1330`, `-1337`, `-1369` |

## Claims to check

1. **Order of the tests** (design §5.1): no route, in time, overtaken, limits. Codes 3, 5 and 2 are the issuer's and exist only for a request in time.
2. **A late request on an account with a request limit** is counted, and the network's answer stands (S53, S54; `STANDIN-043` to `-045`).
3. **A repeat of a request from before the limit** is counted by the limit and changes nothing else (S56, `STANDIN-051`). The source's line said that no byte of the AUTH slot changes, which contradicts `LIMIT-020`.
4. **An approval that is never advised** stays `PENDING` past the day its hold would have ended (S59); an advice after that day gives a whole term (S60).
5. **Versions 5 and 6** differ in `network_next` alone when nothing is late and no advice occurs (`STANDIN-009`).
6. **The invariants miss nine wrong programs** (proof §11.2). They are stated, not repaired.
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

`RULES-STANDIN` 001 to 091; `ENGINE-OPS` 079 to 099; `ENGINE-TICK` 039 to 045; `ENGINE-SETTLE` 089 to 092; `ENGINE-RUN` 228 to 234; `WORLD` 465 to 535; `PROOF` 1318 to 1375. World property W21, draw concerns 14 to 16, mutation kinds 54 to 64. Defective subject D37, self-check X19. No number in `BREAKS.md`: no break was found.

**Bytes given back.** The base held `32..40` of AUTH and of APPROVAL for stand-in (`rules-design.md` §12). Version 6 uses AUTH `32..39` and nothing of APPROVAL but bit 2 of `legs`. The row is gone from §12, so **APPROVAL `32..40`, with `32..36` in it, is free again and unused by version 6**. It is written by nobody and must be zero (`INV-013`), and the text hands it to no other use. APPROVAL byte 51 is untouched as well; §12 holds it for reversal and clearing in parts, as in the base. In the tables that both models leave after 200 streams and the 63 examples (22,076 approval slots each) bytes 32 to 35 and byte 51 are 0.

## Forks taken, for Julian

Each with the reading that is cheaper to reverse, which is also my recommendation.

1. **A year cannot change from version 5 to 6** (design §12). At a barrier of a version 5 run `network_next` is 0 and the issuer's `window_next` is not, so VS1 fails from the start. A manifest that names 6 runs at 6 throughout; `--apply-rules 6` on it is accepted and changes nothing, any other value is refused, and so is 6 on another manifest. The alternative is a rule that starts the network's number in the middle of a year: it could be added later as a version of its own.
2. **The timer is 2 seconds.** The one published figure known is another network's reported 10 seconds, from a summary. The value is a parameter, so nothing depends on it.
3. **Limits do not accumulate over the days of an outage.** The printed debit limits do. AUTH has one free byte beside the counters; design §17 keeps the question.
4. **Six settings of the generator stand in the manifest as well** (usual and slow answer, silence, delay of the advice). The alternative is constants, which nobody could vary.
5. **The set `standin`** is its own small world of eleven weeks. `limits` at version 6 uses the network's limits up almost never.
6. **The matrix runs 25 more cells in the merge gate** (`PROOF-1338`), although version 6 changes no chain. If the gate is too slow, this is the first line to move to `release`.
7. **An approval without its advice is counted in the output of `run`** (line `advices`), and is no failure at the end.

## Existing lines changed

121 lines, no marker, none lost; before and after at the end of this page. Most are lists of versions that now end with 6. They keep `[x]` where they had it, by the marker rule in the headers of the specs files. Lines that are untrue at 6 end at 5 and have a counterpart: 23 in the rules, 10 in the engine (`SETTLE-086` ends "is 3, 4 or 5"), and `PROOF-1197` for V28.

Two examples files: X2 of `approval-life-examples.md` now has 7 as the unknown version. The headers of `rules-specs.md` and the tables of `card-year-design.md` name version 6.

## For the builders

These Rust tests take 6 as an unknown version (found by a search for the number, so perhaps not all): `src/world/mutate/tests/payments.rs:201`, `src/world/mutate/tests.rs:225`, `tests/world-params/pay.rs:223` and `:596`, `oracle/tests/payments.rs:154`, `oracle/tests/approval_life.rs:1599`, `oracle/tests/late_fee.rs:1165`, `oracle/src/state_tests.rs:859`. Tests that take kind 7 as unknown were not searched.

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
| WORLD-085 | 3, 4 or ... or 5), or | 3, 4, 5 or ... or 6), or |
| WORLD-088 | 3, 4 or ... or 5, and | 3, 4, 5 or ... or 6, and |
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
| WORLD-191 | is not 5 ... 5 and | is neither 5 ... 5 nor 6 and |
| WORLD-194 | 3, 4 or ... or 5, `payments` | 3, 4, 5 or ... or 6, `payments` |

### proof/proof-specs.md

| Line | Before | After |
|---|---|---|
| PROOF-575 | 3, 4 or ... or 5. | 3, 4, 5 or ... or 6. |
| PROOF-577 | 3, 4 and ... and 5, then | 3, 4, 5 and ... and 6, then |
| PROOF-646 | 3, 4 or ... or 5 and | 3, 4, 5 or ... or 6 and |
| PROOF-666 | 3, 4 and ... and 5, also | 3, 4, 5 and ... and 6, also |
| PROOF-597 | 3, 4 and ... and 5, then | 3, 4, 5 and ... and 6, then |
| PROOF-1197 | V27 and V28 | V27 and, where that version is 4 or 5, V28 |
