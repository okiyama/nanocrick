# Rules version 5, the request limit and the mid-year rule: for the inspector

Branch `cc/v5-text`, base `cc/v4` at `7c39fd22`, head `4db0a73f`, seven commits, not pushed. Worktree `/home/julian/Projects/nanocrick-v5-text`. Documents and Python only: `docs/intent/gym/card-year/` and `gym/card-year/third-model/mid-year-rule/`. Source: `origin/claude/sk-mid-year-rule` at `5835ebf2`.

Read in this order: `rules/mid-year-rule-design.md`, `rules/mid-year-rule-examples.md` (K1, K4, K8, K19, K31; Y1, Y9, Y11, Y12, Y14 to Y17), `rules/mid-year-rule-specs.md`, `decisions/mid-year-rule.md`; then engine §3.5 and §5.7, world §2.7 and §4.7, proof §7 to §9.7 and §13.

## What was run

Python 3, in the worktree, no lock, on 29 December from 19:42 to 20:02; no suspend in that time (`journalctl -k`). The model files are as committed in `219f53ba`; the commits after it touch one sentence each in three design documents, and neither the examples nor the specs.

| Command (in `gym/card-year/third-model/mid-year-rule/`) | Result |
|---|---|
| `limit_check.py examples` | both models equal the hand-worked values on 46 of 46 sections (K1 to K31, Y1 to Y13, Y16 and the runs of Y14), 2,105 values each |
| `limit_check.py raised` | 1,147 numbers of the results raised by one, one at a time: 0 not noticed |
| `limit_check.py misreadings 300` | 35 of 35 planted misreadings show as a difference on the streams, and each breaks at least one worked example. Two show on few streams: 7 of 300 for a request beyond the log, 19 for kind 6 at version 4. Six pass every invariant |
| `limit_check.py compare 1500` | 1,500 streams, 400,716 records, 71,904 barriers: 0 differences, 0 violated invariants. Versions 4 and 5 agree at every barrier before the first `LIMIT_SET`. 11,268 changed runs equal the run of version 5 throughout: 1,210 changed inside a window, 5,026 with a hold open that expires later, 4,805 with a payment owed, 44 with a late fee of the running cycle. A change after the limit differs in 2,688 of 2,688 |
| `limit_check.py planted` | 8 of 8 planted images give only the invariant wanted; the six wrong programs of the table in design §7 pass every invariant and give another run |
| `limit_check.py vectors` | 120 vectors, both models equal on all: 109 at version 5, 11 below, 100 with a change of version, 61 with a code 5, 92 with a dead-lettered kind 6 |
| `judge.py` | all 57 cases as wanted: the complete comparison passes, each spoiled one is failed or incomplete by the line named, both forgeries pass. The refusals of Y15 agree |
| `limit_world.py` | the generator reproduces the pinned ingress digests of `fees` and `expiry`. `limits`: 11,034 records, 3,598 requests, 411 refused at the limit, 20 limits; every situation of the limit floor occurs, the rarest 8 times; 24 July barriers have a hold cleared later, one that expires later and a late fee. The mutation kinds 47 to 53 act as world §8.3 says |
| `limit_world.py change` | `limits` changed at the epochs 1, 185 (July) and 214, with all kills and N1 to N5: *passed* beside `Z`, and shown for a year; alone *incomplete*, by `SWITCH-015` and `-052` |

By script, not in the repository, over all four leaves: 2,510 lines, ids unique, none of the base lost; 285 new lines, all `[ ]`, each with exactly one "shall" and no "should", "may" or "might"; each cited by a design document (the lines of `LIMIT` and `SWITCH` by the index in design §13); every cited id exists; section references of new text exist.

## Conditions of ruling 2.2

| Condition | Where |
|---|---|
| "Attested" wherever R4 is claimed | rules design §9, §9.1, §10.5; `SWITCH-049`; proof §9.7, §13.1, §13.2, `PROOF-1307`; engine §5.7; the area table of `card-year-design.md`; the decision document |
| A test on the assembled chain: a life of the version before has three operators | `RUN-214`, `RUN-215`, `PROOF-1303`; proof §9.7 says that the test shows the assembly the lives use and does not observe the lives |
| The floor for a hold that expires after the change | `SWITCH-051`, and in July `SWITCH-048`; Y9, Y16 |
| The successor manifest is the next step, not specified | decision document, *Selection*; rules design §9.2; proof §13.2 |

## Claims to check

1. **Before the first accepted `LIMIT_SET` versions 4 and 5 give one table** (`LIMIT-002`, `SWITCH-001`, design §9.1). An argument, and shown by the models on every stream.
2. **The order** route, open account, limit, funds (`LIMIT-028` to `-031`), and that the count is made whatever the later answer is (`LIMIT-026`).
3. **An overtaken request on a limited account is refused** (HR-M4, `LIMIT-022`). A leg from before the limit that is repeated may use the limit up (M6, `LIMIT-027`, K15).
4. **Nothing of versions 3 and 4 changes its meaning at the change** (design §8): hold that expires later Y9, late fee Y10 and Y11, owed payment Y12, open window Y5.
5. **What a comparison cannot see** (design §10.5): two forgeries pass. `judge.py` makes both and they pass; `PROOF-1310` keeps it so.
6. **VL1 to VL5 miss six wrong programs** (design §7). A table of N5, judged alone by version 5, violates none of them.
7. **`card.limit` writes AUTH only** (`LIMIT-015`, engine §3.5, `PROOF-1287`). The engine's ownership check would not notice a write to LEDGER.
8. **The operator order and masks**, 132 and 25 matrix cells, epochs and survivors 39, 40, 41, 42 of `Y1-aimed`: counted by hand.
9. **A life that finds its stop reached** ends in order (`SWITCH-053`, `RUN-222`, `PROOF-1248`).

## Changed against the source, and why

- It stands on version 4 as the tree has it. The source called itself version 4 and had neither expiry nor `payments_owed`. The version before is 4 throughout; a change from any other version is refused.
- Numbers of the rulings: version 5, kind 6, code 5, VL1 to VL5, HR-M1 to HR-M9, facet `LIMIT`.
- `SWITCH-051` (a hold that expires), `-052` (an owed payment) and `-053` (a run at its stop) are new. `SWITCH-053` is the second half of the source's `SWITCH-038`. Seven more `SWITCH` lines had several "shall" and were reworded.
- Examples are named K and Y, because L and X belong to version 4. The numbers of Y1 were worked again, since the year now also holds a late fee, an expiry and an owed payment.
- The models are new on top of version 4's two, not the source's. `limit_a` tests the limit in front of the decision; `limit_b` filters what version 4 decided and keeps the three fields as one number. The judge is the source's, brought to version 5 and to the new floors.
- Engine, world and proof text about the limit is new; the source had none.
- Nothing about stand-in, reversal, interest or disputes is written, except in lists of what does not exist.

## Numbers taken

`RULES-LIMIT` 001 to 051; `RULES-SWITCH` 001 to 053; `ENGINE-OPS` 056 to 078; `ENGINE-TICK` 035 to 038; `ENGINE-RUN` 210 to 226; `WORLD` 405 to 464 without 422; `PROOF` 1237 to 1315 without 1244. World property W20, draw concern 13, mutation kinds 47 to 53. Code name `CARD-E-VERSION` (64).

## Forks taken, for Julian

Each with the reading that is cheaper to reverse; that reading is also my recommendation.

1. **A floor for an owed payment** (`SWITCH-052`), beyond the ruling, which names only the hold. The alternative is an example alone (Y12).
2. **The year needs the expiring hold at its July change** (`SWITCH-048`), beside the hold that is cleared and the late fee of ruling M9.
3. **The generated year alone gives *incomplete*.** It has no barrier inside a window and no payment owed. The comparison passes with the hand-made stream `Z` beside it. The alternative is a generator that makes both, against well-formedness.
4. **`[x]` lines that version 5 widens stay as they are for 4 or lower and get a `[ ]` counterpart.** Only plain lists of versions are extended in place.
5. **Two markers went from `[x]` to `[ ]`**: `ENGINE-RUN-045` and `ENGINE-RUN-134` fix the order of start checks, into which version 5 puts new ones. This departs from "change the marker of no line": as worded they are not true until built. The alternative is to split each into an old and a new line.
6. **How a process gets the version before**: a field `apply_version` of `Options`, one switch `unchecked_change` for the two refusals, a function `stands_at_stop`; at the command `--apply-rules`, `--stop-at-epoch`, `--unchecked-change`.
7. **The issuer takes only the value 1 as consent**, so a chain without `card.limit` declines everything at version 5.
8. **`epochs.tsv` gets a line `applied`**, only for a life that applies another version than the manifest's. Files of other runs stay the same to the byte.
9. **World**: five settings, a year-long small set `limits` with limits from August, seven mutation kinds, no count of limits in the output of `run`.
10. **A suite of its own, `attack change`**, with the results passed (0), failed (1), incomplete (2). `matrix` runs a version 5 stream in the merge gate as well, 25 cells.
11. **Any record of kind 6 makes the program refuse a change after it, also one that fails a check** (M7, `SWITCH-011`), although the outcome is defined there (Y8).

## Existing lines changed

108 lines; before and after of each are at the end of this page. Two markers changed (fork 5). `ENGINE-OPS-055` and `ENGINE-TICK-024` said "or higher" and are narrowed to end at 4; `ENGINE-OPS-077` and `ENGINE-TICK-036` say what holds at 5. The headers of the four specs files name the new versions.

A script searched the unchanged lines of the rules and engine leaves for AUTH slots, response codes, record kinds, the operators, the cycle close, and the words "no other", "only", "never" and "unchanged". I read the hits against the new lines, leaving out those on payments and fees and many of them only in their first 300 characters, and found no contradiction. In the world and proof leaves I looked only at lines that name a version, a partition or the operators.

## Seen in the text of the versions before, not changed

- `WORLD-235` gives the joint rules between settings and does not mention the one of §2.6, already at version 4.
- `gym/card-year/README.md` names versions 1 to 3 as those the program follows.

## Not verified

- No Rust was built or run. No line is tested against the program, and the models were not compared with the Rust oracle.
- What engine §5.7 and proof §9.7 rest on (a process told its version, the thread count seen from outside, the phase written at each change of it) was not tried in code.
- `PROOF-1263` is near certain, not certain: a repeated leg is counted at 17 of the 20 limits of `limits`, and the fixture picks three. The Rust draw was not made.
- Run times. `attack change` starts some hundreds of processes at `fast`; whether that and 25 more matrix cells fit the five minutes of the merge gate is open.
- The digests of `limits` are not pinned; only the Python generator has made the stream. It reproduces the pinned ingress digests of `fees` and `expiry`.
- The judge attacks itself (Y17), but judge and models come from one author. Their agreement is weaker evidence than two strangers would give.
- The 78 proof lines were checked against the design by reading, not by a second reader.
- No published source for a request limit was looked for beyond what the card year has opened; it is labelled a house rule.

## The changed lines, before and after

"..." separates the places of one line; a word or two of context is given on each side.

### engine/engine-specs.md

| Line | Before | After |
|---|---|---|
| ENGINE-OPS-001 | The intake | Where `R` is 4 or lower, the intake |
| ENGINE-OPS-055 | is 4 or higher, `card.edge`, | is 4, `card.edge`, |
| ENGINE-OPS-017 | When `card.issuer` | Where `R` is 4 or lower, when `card.issuer` |
| ENGINE-TICK-024 | or higher, `Settlement` | or 4, `Settlement` |
| ENGINE-RUN-143 | `assemble` shall | Where `Options::apply_version` is `None`, `assemble` shall |
| ENGINE-RUN-144 | 2, 3 or ... or 4 and | 2, 3, 4 or ... or 5, `Options::apply_version` is `None` and |
| ENGINE-RUN-145 | 2, 3 and ... and 4, then | 2, 3, 4 and ... and 5, then |
| ENGINE-RUN-146 | 2, 3 and ... and 4, then | 2, 3, 4 and ... and 5, then |
| ENGINE-RUN-148 | 2, 3 and ... and 4, then | 2, 3, 4 and ... and 5, then |
| ENGINE-RUN-004 | or `RUN_TAG`. | or `RUN_TAG`, except that `Options::apply_version` may carry the version that `NC-GYM-CARD-ENGINE-RUN-211` admits for `R`. |
| ENGINE-RUN-007 | `assemble` shall | Where `R` is 4 or lower, `assemble` shall |
| ENGINE-RUN-008 | Where `Topology::partition` is | Where `R` is 4 or lower, where `Topology::partition` is |
| ENGINE-RUN-011 | If `assemble` | Where `R` is 4 or lower, if `assemble` |
| ENGINE-RUN-029 | If the | Where `R` is 4 or lower, if the |
| ENGINE-RUN-036 | 2, 3 and ... and 4, then | 2, 3, 4 and ... and 5, then |
| ENGINE-RUN-045 | manifest content, length of ... the stream, kind of ... marker [x] | manifest content, the version to be applied, a partition that does not fit its chain, length of ... the stream, a change of version that the stream does not allow, kind of ... marker [ ] |
| ENGINE-RUN-134 | its checks of partition, ... of partition, batch ... marker [x] | its checks that need no manifest, of a ... of a partition into stages of three or of four operators, batch ... marker [ ] |
| ENGINE-RUN-136 | the stream), then | the stream, and what `engine-design.md` §5.7 refuses there), then |

### proof/proof-specs.md

| Line | Before | After |
|---|---|---|
| PROOF-575 | 2, 3 or ... or 4. | 2, 3, 4 or ... or 5. |
| PROOF-577 | 2, 3 and ... and 4, then | 2, 3, 4 and ... and 5, then |
| PROOF-646 | 2, 3 or ... or 4 and | 2, 3, 4 or ... or 5 and |
| PROOF-666 | 2, 3 and ... and 4, also | 2, 3, 4 and ... and 5, also |
| PROOF-099 | When a | Where the rules version of the manifest is 4 or lower, when a |
| PROOF-165 | The full | Where the rules version of the manifest is 4 or lower, the full |
| PROOF-166 | is `fast`, `card-year | is `fast` and the rules version of the manifest is 4 or lower, `card-year |
| PROOF-167 | If `card-year | Where the rules version of the manifest is 4 or lower, if `card-year |
| PROOF-169 | When a | Where the rules version of the manifest is 4 or lower, when a |
| PROOF-173 | When `card-year | Where the rules version of the manifest is 4 or lower, when `card-year |
| PROOF-813 | When a | Where the rules version of the manifest is 4 or lower, when a |
| PROOF-597 | 2, 3 and ... and 4, then | 2, 3, 4 and ... and 5, then |

### rules/rules-specs.md

| Line | Before | After |
|---|---|---|
| RULES-WIRE-124 | 2, 3 and ... and 4, then | 2, 3, 4 and ... and 5, then |
| RULES-WIRE-013 | 2, 3 or ... or 4), in ... line `rules_version`. | 2, 3, 4 or ... or 5), in ... line `rules_version`, except that the record of one life of a run whose lives apply different versions names the version that this life applied (`SWITCH-018`). |
| RULES-WIRE-070 | If a | Where the run parameter `R` is 4 or lower, if a |
| RULES-WIRE-103 | The card | Where the run parameter `R` is 4 or lower, the card |
| RULES-WIRE-109 | The card | Where the run parameter `R` is 4 or lower, the card |
| RULES-WIRE-113 | When a | Where the run parameter `R` is 4 or lower, when a |
| RULES-AUTH-008 | When an | Where the run parameter `R` is 4 or lower, when an |
| RULES-AUTH-011 | When an | Where the run parameter `R` is 4 or lower, when an |
| RULES-AUTH-013 | When an | Where the run parameter `R` is 4 or lower, when an |
| RULES-AUTH-015 | When an | Where the run parameter `R` is 4 or lower, when an |
| RULES-AUTH-027 | When the | Where the run parameter `R` is 4 or lower, when the |
| RULES-AUTH-028 | When the | Where the run parameter `R` is 4 or lower, when the |
| RULES-AUTH-048 | When a | Where the run parameter `R` is 4 or lower, when a |
| RULES-SETTLE-026 | to 14, which no stream produces, like ... and 15), the | to 14 like ... and 15; no stream produces 6 to 14, nor 5 where the run parameter `R` is 4 or lower), the |
| RULES-SETTLE-027 | to 14, which no stream produces, like ... and 15), the | to 14 like ... and 15; no stream produces 6 to 14, nor 5 where the run parameter `R` is 4 or lower), the |
| RULES-SETTLE-057 | When an | Where the run parameter `R` is 4 or lower, when an |
| RULES-INV-013 | AUTH slot; 28 | AUTH slot, its bytes 40 to 45 excepted where the run parameter `R` is 5 or higher; 28 |

### world/world-specs.md

| Line | Before | After |
|---|---|---|
| WORLD-005 | §2.4, §2.5 or ... or §2.6 the | §2.4, §2.5, §2.6 or ... or §2.7 the |
| WORLD-243 | 2, 3 and ... and 4, then | 2, 3, 4 and ... and 5, then |
| WORLD-244 | 2, 3 and ... and 4, an | 2, 3, 4 and ... and 5, an |
| WORLD-303 | 2, 3 or ... or 4, and ... is 3 or ... or 4, and ... is 4, and | 2, 3, 4 or ... or 5, and ... is 3, 4 or ... or 5, and ... is 4 or 5, and |
| WORLD-304 | for any other number an ... other number an `Unknown` | for any number above ... any number above 5 and for 0 an `Unknown` |
| WORLD-305 | 2, 3 and ... and 4, then | 2, 3, 4 and ... and 5, then |
| WORLD-344 | than 3 and ... and 4, an | than 3, 4 and ... and 5, an |
| WORLD-345 | version 3 or ... or 4 parameters | version 3, 4 or ... or 5 parameters |
| WORLD-346 | version 3 or ... or 4 parameters | version 3, 4 or ... or 5 parameters |
| WORLD-374 | than 4, an | than 4 and 5, an |
| WORLD-375 | version 4 parameters lies | version 4 or 5 parameters lies |
| WORLD-376 | version 4 parameters is | version 4 or 5 parameters is |
| WORLD-377 | version 4 parameters whose | version 4 or 5 parameters whose |
| WORLD-349 | or 4, their | or higher, their |
| WORLD-378 | is 4, `world::generate` | is 4 or higher, `world::generate` |
| WORLD-379 | is 4, when | is 4 or higher, when |
| WORLD-387 | is 4, `world::generate` | is 4 or higher, `world::generate` |
| WORLD-085 | 2, 3 or ... or 4), or | 2, 3, 4 or ... or 5), or |
| WORLD-088 | 2, 3 or ... or 4, and | 2, 3, 4 or ... or 5, and |
| WORLD-091 | to 4 with | to 5 with |
| WORLD-216 | §2.4, §2.5 or ... or §2.6, or | §2.4, §2.5, §2.6 or ... or §2.7, or |
| WORLD-273 | 2, 3 or ... or 4, the | 2, 3, 4 or ... or 5, the |
| WORLD-276 | 2, 3 or ... or 4, the | 2, 3, 4 or ... or 5, the |
| WORLD-278 | 2, 3 and ... and 4 has | 2, 3, 4 and ... and 5 has |
| WORLD-279 | 2, 3 or ... or 4 lacks | 2, 3, 4 or ... or 5 lacks |
| WORLD-358 | is 3 or ... or 4, the | is 3, 4 or ... or 5, the |
| WORLD-359 | is neither 3 nor 4 ... nor 4 has a | is none of 3, 4 ... 3, 4 and 5 has a |
| WORLD-360 | is 3 or ... or 4 lacks | is 3, 4 or ... or 5 lacks |
| WORLD-361 | version 3 or ... or 4 manifest | version 3, 4 or ... or 5 manifest |
| WORLD-381 | is 4, the | is 4 or 5, the |
| WORLD-382 | is 4, the | is 4 or 5, the |
| WORLD-383 | is not 4 ... not 4 has one | is neither 4 ... neither 4 nor 5 has one |
| WORLD-384 | is 4 lacks one | is 4 or 5 lacks one |
| WORLD-385 | version 4 manifest has | version 4 or 5 manifest has |
| WORLD-386 | is 4, the | is 4 or higher, the |
| WORLD-280 | 2, 3 and ... and 4 and | 2, 3, 4 and ... and 5 and |
| WORLD-313 | 2, 3 and ... and 4. | 2, 3, 4 and ... and 5. |
| WORLD-325 | 2, 3 or ... or 4, then | 2, 3, 4 or ... or 5, then |
| WORLD-113 | If a | Where the manifest's rules version is not 5, if a |
| WORLD-121 | If a | Where the manifest's rules version is not 5, if a |
| WORLD-128 | If, in | Where the manifest's rules version is not 5, if, in |
| WORLD-223 | `world::check` shall | Where the manifest's rules version is not 5, `world::check` shall |
| WORLD-225 | When the | Where the manifest's rules version is not 5, when the |
| WORLD-281 | 2, 3 or ... or 4 is | 2, 3, 4 or ... or 5 is |
| WORLD-282 | 2, 3 or ... or 4, the | 2, 3, 4 or ... or 5, the |
| WORLD-283 | 2, 3 or ... or 4, the | 2, 3, 4 or ... or 5, the |
| WORLD-284 | 2, 3 or ... or 4, a | 2, 3, 4 or ... or 5, a |
| WORLD-285 | 2, 3 or ... or 4, a | 2, 3, 4 or ... or 5, a |
| WORLD-286 | 2, 3 and ... and 4, `world::check` | 2, 3, 4 and ... and 5, `world::check` |
| WORLD-388 | version 4, a | version 4 or 5, a |
| WORLD-389 | is not 4, where | is neither 4 nor 5, where |
| WORLD-312 | 2, 3 and ... and 4, `world::check` | 2, 3, 4 and ... and 5, `world::check` |
| WORLD-132 | 2, 3 and ... and 4, or | 2, 3, 4 and ... and 5, or |
| WORLD-150 | 2, 3 or ... or 4, `payments` | 2, 3, 4 or ... or 5, `payments` |
| WORLD-287 | other value, in | other value but 5, in |
| WORLD-289 | 2, 3 or ... or 4, `world::mutate` | 2, 3, 4 or ... or 5, `world::mutate` |
| WORLD-364 | version 3 or ... or 4 base | version 3, 4 or ... or 5 base |
| WORLD-394 | version 4 base unchanged | version 4 or 5 base unchanged |
| WORLD-164 | to 4) and | to 4, 7 at version 5) and |
| WORLD-191 | Where the caller | Where the base manifest's rules version is not 5 and the caller |
| WORLD-194 | 2, 3 or ... or 4, `payments` | 2, 3, 4 or ... or 5, `payments` |
