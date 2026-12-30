# For the builders of rules version 5

Read from the source on `cc/v5-text`. Nothing here was compiled or run in Rust. Paths are below `gym/card-year/`. "Line n" is a line of the file on that branch.

## A. Lines marked `[x]` that now name version 5

The present program knows versions 1 to 4 (`src/wire/consts.rs:6`, `RULES_VERSIONS`; `oracle/src/plan.rs:44`). By the header of each specs file a version that the program does not follow yet is not counted for a marker, so the lines below keep `[x]`. They fall into three groups. The lane named in the last column makes each true at 5 and adds the test at 5; a line of group 1 whose test at 5 is missing when the lane ends goes to `[ ]`.

### A1. Says something about 5 that the program does not do yet

| Lines | At 5 today | To build | Lane |
|---|---|---|---|
| ENGINE-RUN-144 | `start` refuses with `CARD-E-MANIFEST` | `RULES_VERSIONS` to `1..=5`; run constants from a `V5` manifest: `src/run/constants.rs` must take payments, late fee amounts and term from it | pipeline, tested in the join |
| WORLD-303, 273, 276, 279 | `Rules::of(5)` is `Unknown`: no payment lines written or asked for | `Rules::V5` in `src/world/params.rs`; its `payments()`, `fees()`, `holds()` answer. `src/world/manifest.rs` 176 to 290 asks through these, so most of it follows | world |
| WORLD-345, 346, 358, 360, 361 | no late fee amounts at 5 | the same | world |
| WORLD-375, 376, 377, 381, 382, 384, 385, 386 | no hold settings at 5 | the same | world |
| WORLD-349, 378, 379, 387 | `generate` refuses 5 | the generator for `V5`; needs the oracle at `R` = 5 | world, after the oracle |
| WORLD-085, 088 | a request for 5 is refused before the directory is looked at | follows from `V5` | world |
| WORLD-091 | the writer has no version 5 lines | the lines of `world-design.md` §6.1 (WORLD-423, 424) | world |
| WORLD-281 to 285, 388 | `src/world/check.rs:145` judges an unknown version as version 1 | follows from `V5`; look at each `match` on `Rules` | world |
| WORLD-109 | no W20 | W20 (WORLD-436 to 439) | world |
| WORLD-150, 194, 289, 364, 394 | `mutate` refuses a base of version 5 | the `V5` arms of `src/world/mutate/targets.rs`, `edit.rs`, `src/world/edited.rs` | world |
| WORLD-164 | the "lowest code above the highest kind" is 7 only when `RecordKind::all(5)` ends with 6 | `edit.rs:166` derives it from `RecordKind::all`; follows from the wire part | pipeline (wire), tested by world |

### A2. A refusal that no longer covers 5: true as worded, but the program refuses 5 too

No sentence is false today. When 5 becomes known, the set in the code grows and the tests of A4 have to change.

RULES-WIRE-124; ENGINE-RUN-036, 145, 146, 148 (pipeline). WORLD-243, 244, 278, 280, 286, 287, 304, 305, 312, 313, 325, 344, 359, 374, 383, 389, 132 (world).

`WORLD-287` and `WORLD-304` leave 5 to `WORLD-443` and `WORLD-413`.

### A3. Changed, and true now

- Bounded to `R` of 4 or lower, or to a manifest that is not of version 5: ENGINE-OPS-001, 017, 055; ENGINE-TICK-024; ENGINE-RUN-007, 008, 011, 029; RULES-WIRE-020, 070, 103, 109, 113; RULES-AUTH-008, 011, 013, 015, 027, 028, 048; RULES-SETTLE-057; PROOF-099, 165, 166, 167, 169, 173, 813; WORLD-113, 121, 128, 191, 223, 225, 242. **Do not delete the branch for 4 and lower when you add the one for 5.**
- ENGINE-RUN-143 and 004: `Options::apply_version` does not exist, so nothing departs from them. RUN-143 needs `None` in the test when the field comes.
- RULES-SETTLE-026, 027: `confirm` in `src/settle/settlement.rs` turns every code but 0 and 1 into `DECLINED`, 5 included. No change in settlement is needed for code 5.
- WORLD-005, 216: they cite a section more (§2.7); its bounds are WORLD-410, 411 and 427.

ENGINE-RUN-045, 134, 136, PROOF-575, 577, 597, 646, 666, RULES-WIRE-013 and RULES-INV-013 also changed and are `[ ]`.

### A4. Tests that use 5 as the unknown version

They pass today and fail, or stop testing what they say, as soon as 5 is known. Use 6. Search again after the merge: `6` is unknown only until stand-in.

| File | Lines | Note |
|---|---|---|
| `tests/run-start.rs` | 1040, 1354 | to 6 |
| `tests/run-start.rs` | 1022 | the case is "damaged, whatever the number": it may stay green with 5, but its comment is then wrong. To 6 |
| `tests/run-assemble.rs` | 101 | `UNKNOWN: [0, 5, 99, u32::MAX]`, used at 313, 408, 695. Lines 406 and 407: a literal `Options` with every field, which no longer compiles when fields are added; and the partition `2,2` is a good one at version 5 |
| `tests/proof-core/versions.rs` | 298, 330, 338, 365, 385, 404 | with the comment at 320 to 323. At 330 the pair `[4, 5]` becomes `[4, 6]` or `[4, 5, 6]`: 5 then joins 4 as a manifest the reader refuses for missing lines |
| `tests/wire.rs` | 336 to 349, 385 | `RunParams`; the test name says 1 to 4 |
| `tests/wire.rs` | 1163, 1641, 1644 | kinds and layouts of an unknown version. At 5 a payment is known, `payments_owed`, `cycle_late_fee` and `late_fee` exist, and AUTH has fields at 40 to 45 |
| `tests/world-params/pay.rs` | 222, 223, 236, 256, 273, 513, 571, 596, 611, 662, 663 | at 596 the list has 6 already: take 5 out |
| `tests/world-params/fees.rs` | 150, 315 | |
| `tests/world-params/holds.rs` | 128, 317, 378, 464 | |
| `tests/world-check/holds.rs` | 240 | 5 now reports W19; the test name says "than 4" |
| `tests/world-check/payments.rs` | 622 | |
| `src/world/mutate/tests/payments.rs` | 201, 495 | at 201 take 5 out, 6 is there |
| `src/run/inputs/tests.rs` | 200 | |
| `oracle/src/state_tests.rs` | 855 | the loop before it, `1..=4` at 846, grows to 5 |
| `oracle/tests/approval_life.rs` | 1584 | rests on example X2 of `approval-life-examples.md`, which now says 6 |
| `oracle/tests/late_fee.rs` | 1161 | |
| `oracle/tests/payments.rs` | 154 | |

Found by a search for the number 5 beside a version, in assignments, calls, lists and manifest texts. A 5 that reaches a test by another way would be missed: after `RULES_VERSIONS` grows, run every target once before writing new code and compare the red tests with this list.

Tests that fix something else that version 5 changes:

- `tests/proof-matrix.rs:130` fixes the four streams of the matrix at `fast`; `PROOF-1268` adds `limits` at every scale. See *Timing* below.
- `tests/alloc.rs:91` and `tests/ops/obligations.rs:9` list three operators.
- `src/world/request.rs:9` and `src/world/mutate.rs:123` have arrays of 46 kinds; version 5 has 53.
- `src/proof/kills.rs`, `digest.rs`, `rundir.rs`, `check.rs` ask in places for `version() == 2` alone. Versions 3 and 4 have the same gap there; the proof lanes that close it for them must close it for 5 too.

### Timing

Nobody has measured the new cells. The pipeline lane should time the 25 cells of `limits` at `fast` as soon as `limits` runs, and `card-year attack change` over Y1 and Y16 as soon as the command runs. If the five-minute tier cannot hold them, `PROOF-1268` and `PROOF-1300` ("at every scale") are the two lines to change, and Julian decides that (fork 10).

## B. Proposed lanes

288 new lines, and the changed ones of part A. In order:

| Step | Lane | Starts from | Lines |
|---|---|---|---|
| 1a | **oracle** | the text | PROOF-1280. Implements LIMIT-001 to 047 in `oracle/`; closes none of them alone |
| 1b | **wire**, first commits of the pipeline lane | the text | LIMIT-004, 005, 011 to 013; `RecordKind::LimitSet`, code 5, the AUTH layout, `RULES_VERSIONS` |
| 2a | **pipeline** | 1b | LIMIT-001 to 003, 006 to 010, 014 to 047; OPS-056 to 078; TICK-035 to 038; RUN-210, 225, 226 |
| 2b | **world** | 1a and 1b | WORLD-405 to 421, 423 to 464 |
| 3 | **join**: the process that applies version 4 | 1a, 2a, 2b merged | RUN-144; RUN-211 to 224 and 227; SWITCH-001 to 011, 037 to 039, 043, 053 |
| 4a | **proof 1**: commands, checker, limit cases | 3 | PROOF-1237 to 1243, 1245 to 1252, 1259 to 1266, 1270 to 1279, 1281 to 1290, 1294, 1296; LIMIT-048 to 051 |
| 4b | **proof 2**: matrix, kills, mutants, allocations | 4a | PROOF-1253 to 1258, 1267 to 1269, 1291 to 1293, 1295, 1297, 1312 to 1315 |
| 5 | **proof 3**: `attack change` | 4a | PROOF-1298 to 1311, 1316, 1317; SWITCH-012 to 036, 040 to 042, 044 to 052 |

1a and 1b run side by side, then 2a and 2b, then 4b and 5. The numbers of ranges are inclusive; WORLD-422 and PROOF-1244 do not exist.

What to know about the order:

- **`limits` is not a run parameter.** `Params` of the oracle and `RunParams` get no new field, only `R` = 5. The repair of all `Params` initializers that version 4 needed does not come back.
- **`RecordKind::LimitSet` and the two fields of `Options` break matches and literals** in `src/world`, `src/proof` and the tests, which are in the same crate. Lane 1b repairs what the kind breaks before 2b starts; otherwise 2a and 2b meet in the same files.
- **2a without a manifest.** Until 2b is merged no accepted manifest says 5. The pipeline lane tests operators, settlement and the chain with run constants built directly, as version 4 did.
- **2b needs the oracle**, not the pipeline: `generate` runs it, and WORLD-456 to 464 count with it.

Lines that need two lanes together:

| Lines | Lanes | Why |
|---|---|---|
| RUN-144, 211 to 224, 227 | pipeline and world | a `Manifest` of version 5 |
| SWITCH-001 to 008 | pipeline and world | the version before under a manifest of version 5 |
| WORLD-349, 378, 379, 387, 456 to 464 | world and oracle | the oracle at `R` = 5 |
| WORLD-164 | wire and world | the highest kind of the version |
| LIMIT-050, PROOF-1277 | join and proof 1 | the line `applied` of `epochs.tsv` |
| PROOF-1264, 1281 to 1286 | all | pipeline, oracle and `limits` |
| PROOF-1303 | join and proof 3 | the pipeline for `apply_version` 4 |
| RULES-INV-013, RULES-WIRE-013, ENGINE-RUN-045, 134, 136 | join, after version 4's own open work on them | |

What to test against, without waiting for another lane:

- `third-model/mid-year-rule/vectors.json`: 124 streams with table hashes, slots, sinks and dead letters. The vectors `a limit after the end` and `an epoch again` hold what no worked example can: a `LIMIT_SET` behind END_OF_STREAM, and a restart at epoch 38 that must still dead-letter a repeated CHECKPOINT. `start` refuses a file of the first kind, so run its records through the operators or the oracle.
- `third-model/mid-year-rule/limit_check.py misreadings` lists 38 ways to misread the rules and the example that catches each; use it as the list of plants.
- `judge.py` holds the verdicts that the judge of `attack change` has to give.
