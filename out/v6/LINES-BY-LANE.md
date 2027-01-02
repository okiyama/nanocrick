# Version 6: the old lines, by lane

Work list for the lanes of `P6.md`: the 420 lines that were marked `[x]` when version 5 was built and are open on `cc/v6` because their words claim rules version 6, and 47 lines that are still `[x]`, name no version, and are reached by what version 6 adds. The 264 new lines of version 6 have their lanes in `P6.md` §1.1 and are not repeated.

Made on 1 January 2027 from `cc/v6` at `a3964d8f` by reading the lines and by scripts over the specs files and the `@spec` citations of the source (`T6/reader/lbl/`). Nothing was compiled or run for it. `lines_by_lane_check.sh` beside this page checks it against the specs files.

The 420 are the rows of `T6/reopened.txt` with first version 6: the 418 of the merge and the two opened after the reader's report (`RULES-AUTH-052`, `RULES-AUTH-054`). An id is written with its leaf, because the rules leaf and the engine leaf both have a `SETTLE-070`: `RULES-LIFE-011` is `NC-GYM-CARD-RULES-LIFE-011`.

## How to read it

- **A line stands in one lane:** the lane that hands it over for its marker. Sections 3 and 6 give every line its lane; the script counts there.
- **Other lanes may owe evidence for it.** They are named with who goes first. For the rules lines and the proof lines sections 4 and 5 say this line by line.
- **test** means: a test of the line at version 6 (its present test one version higher, or a new one) and a plant that breaks the line at version 6, as `P6.md` §1.5 item 5 asks. **code** means that I know the built program does something else at 6, so code comes before the test. **marker** means that the lane adds nothing of its own: it sets the marker when the named evidence is in the `MARKS.txt` of the lanes before it.
- **Decision D-1006:** a line closes when version 6 proves it. 30 lines end at 6 and stay closed. The other 390 also cover version 7 and are opened again by the lane that joins the text of version 7 (section 7).

## 1. Counts

| Lane | Lines that stand in it | rules | engine | world | proof | Evidence owed for lines another lane holds | Version-less lines |
|---|---|---|---|---|---|---|---|
| O6 | 5 | 0 | 0 | 0 | 5 | 170 | 1 |
| W6 | 7 | 0 | 7 | 0 | 0 | 22 | 0 |
| E6 | 69 | 1 | 68 | 0 | 0 | 140 | 4 |
| G6 | 106 | 0 | 0 | 106 | 0 | 2 | 12 |
| J6a | 159 | 153 | 0 | 0 | 6 | 0 | 4 |
| C6 | 41 | 6 | 0 | 0 | 35 | 23 | 16 |
| X6 | 4 | 0 | 0 | 0 | 4 | 0 | 0 |
| J6b | 23 | 23 | 0 | 0 | 0 | 0 | 7 |
| S6 | 6 | 0 | 0 | 0 | 6 | 0 | 3 |
| Z6 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| all | 420 | 183 | 75 | 106 | 56 | | 47 |

J6a's number is large because 150 rules lines bind both programs. For those the oracle lane and the pipeline lane each bring a test and a plant, and J6a sets the marker when both have, which is the rule `P6.md` gives it for the STANDIN lines. J6a writes code for nine of its lines. No old line stands in Z6; Z6 checks at the end that none of the 420 is open without a reason.

## 2. How the lines were divided

1. **World leaf:** G6, all 106. Every one is cited in `src/world`, and outside it only in the `tests/world-*` files.
2. **Engine leaf:** E6, but for seven lines of `RUN` that are decided in `src/wire` or by the list of versions: W6.
3. **Proof leaf:** by the file that holds the behaviour and the owner `P6.md` §1.3 gives that file. Lines about `Model::new`: O6. Command line and run directory: J6a. Checker, output lines of `run` (`digest.rs`) and `report`: C6. `compare` and fixtures: X6. Kill schedule, probe, `measure`: S6.
4. **Rules leaf, 183 lines,** by the paragraphs "Who is bound" of the three specs files and by where each line is cited today:
   - 150 bind the pipeline and the oracle. Marker: J6a. Evidence: O6 for the oracle; W6 where the pipeline decides the line in `src/wire` (20), else E6 (130).
   - 23 are relations at a barrier (V and VL numbers). The pipeline and the oracle produce tables that satisfy them, and the checker is what proves it. Marker: J6b, as the plan has it for `STANDIN-073` to `091`. C6 goes first.
   - 6 bind the checker or the program that shows a statement as text, and no oracle: C6.
   - 3 are about what a manifest or an output records (`RULES-WIRE-013`, `RULES-WIRE-143`, `RULES-LIFE-003`): J6a, after G6. 1 is the refusal of a manifest (`RULES-LIFE-004`): E6, after G6.
5. **A version-less `[x]` line stays `[x]`** when the lane that first makes its part of the program follow version 6 is also the lane that proves it there, so that no joined head carries it unproved. It is **opened now** when that part follows version 6 before the proving lane lands. That is one line, `PROOF-427`.

**Where the plan's lanes do not fit** is in section 10.

## 3. The lines of each lane

Column "Lines" is what the script counts. "(to 6)" after an id: the line ends at version 6.

### O6

Holds five lines about `Model::new` and `Model::last_statement`. Its larger work is evidence: the 170 rows of section 4 that have O6 in the column "oracle" (150 two-program lines, 20 invariants the oracle's own tests check on its tables). For each: the oracle's present test of the line at `R` = 6 and a plant in the oracle. O6 does not wait for the pipeline and does not read it.

| Leaf and section | Lines | Delivers | Shares, and who goes first |
|---|---|---|---|
| proof: 3. Topology, invariants, oracle, determinism / Interface of the oracle (2) | PROOF-206, PROOF-597 | code, test | with PROOF-1353 to 1355; X6 reads the signature of `Params` |
| proof: 7. The late fee (rules version 3) / Interface of the oracle and comparison (2) | PROOF-1065, PROOF-1067 | test |  |
| proof: 8. The expiry of an approval (rules version 4) / The oracle and the expiry cases (1) | PROOF-1205 | test |  |

### W6

The first commits of E6. Holds seven engine lines. Evidence for 22 rules lines of section 4 (column "pipeline or world" W6): layouts, kinds, `slot_count`, refusals of parameters. Four places in `src/wire` are silent at 6; see section 9.

| Leaf and section | Lines | Delivers | Shares, and who goes first |
|---|---|---|---|
| engine: The rules version of a run (6) | ENGINE-RUN-145, ENGINE-RUN-146, ENGINE-RUN-148, ENGINE-RUN-202, ENGINE-RUN-207, ENGINE-RUN-209 | code, test | 145, 146, 148: edge, as ENGINE-RUN-036 below. 202, 207, 209: `RunConstants::new` in `src/wire/plan.rs`; the order of refusals that 202 and 207 name holds at 6 |
| engine: Start: checks of options, manifest and stream (1) | ENGINE-RUN-036 | code, test | edge: tests take 99 as the unknown version. The half "6 is taken" needs `Rules::of(6)` (G6) and is shown by E6 with ENGINE-RUN-144 |

### E6

Holds 68 engine lines and one rules line. Evidence for 140 rules lines of section 4 (column "pipeline or world" E6): the tests of `tests/ops`, `tests/settle` and `tests/request-limit` at `R` = 6 and a plant in the pipeline each. Everything that goes through `assemble`, `start` or a `Manifest` waits for two groups of G6 (section 10, item 1).

| Leaf and section | Lines | Delivers | Shares, and who goes first |
|---|---|---|---|
| approval-life: LIFE: run parameter (1) | RULES-LIFE-004 | test | G6 first: the refusal is the manifest reader's (WORLD-384) and `start` passes it on |
| engine: Operators: declarations (3) | ENGINE-OPS-003, ENGINE-OPS-004, ENGINE-OPS-005 | test | the masks of version 5 hold at 6 |
| engine: Operators: `card.edge` (5) | ENGINE-OPS-006, ENGINE-OPS-007, ENGINE-OPS-008, ENGINE-OPS-049, ENGINE-OPS-046 | test | W6 first (kinds 5 and 6 at version 6). 006, 007: the checks of rules §3.4 for `R` = 6 |
| engine: Operators: `card.network` (9) | ENGINE-OPS-013, ENGINE-OPS-039, ENGINE-OPS-041, ENGINE-OPS-045, ENGINE-OPS-047, ENGINE-OPS-051, ENGINE-OPS-052, ENGINE-OPS-053, ENGINE-OPS-054 | test | W6 first. 041, 051 speak of the LEDGER slot of a `PAYMENT`: the network's new bytes are in AUTH slots |
| engine: Operators: `card.issuer` (6) | ENGINE-OPS-016, ENGINE-OPS-021 (to 6), ENGINE-OPS-042, ENGINE-OPS-043, ENGINE-OPS-025, ENGINE-OPS-026 | test | 025, 026: the issuer neither reads nor writes bytes 32 to 63, so not the network's counters: prove with every content of 32 to 38. 021 ends at 6 |
| engine: Operators: obligations of all three (3) | ENGINE-OPS-028, ENGINE-OPS-030, ENGINE-OPS-048 | test | 030: the sums of version 6 (`standin_sum`) wrap as well. 048: needs `assemble` at 6 |
| engine: Operators: `card.limit`, and what version 5 changes in the others (5) | ENGINE-OPS-056, ENGINE-OPS-070, ENGINE-OPS-072, ENGINE-OPS-073, ENGINE-OPS-074 | test | 070: at 6 the issuer reads two scratch bytes (ENGINE-OPS-081, 090); show that they do not mix. 074: needs `assemble` at 6 |
| engine: Settlement: effect of a TICK (4) | ENGINE-TICK-020, ENGINE-TICK-021, ENGINE-TICK-022, ENGINE-TICK-023 | test |  |
| engine: Settlement: bounds (8) | ENGINE-TICK-026, ENGINE-TICK-027, ENGINE-TICK-028, ENGINE-TICK-029, ENGINE-TICK-030, ENGINE-TICK-032, ENGINE-TICK-033, ENGINE-TICK-015 | test | 015: no panic for any table, with any bytes 32 to 38 and responses 6 and 7 in it |
| engine: Settlement: what version 5 adds (2) | ENGINE-TICK-035, ENGINE-TICK-037 | test | 037: at 6 the step also writes in AUTH bytes 32 to 38 (the reset of the two counters); what it writes still does not depend on bytes 40 to 47 |
| engine: Settlement: which approvals a step visits (3) | ENGINE-SETTLE-070, ENGINE-SETTLE-076, ENGINE-SETTLE-078 | code, test | with ENGINE-SETTLE-089 to 092: at 6 the wrapper notes an `ADVICE` too, and 070 and 076 are proved with that |
| engine: Settlement: what a late fee reads (8) | ENGINE-SETTLE-080, ENGINE-SETTLE-081, ENGINE-SETTLE-082, ENGINE-SETTLE-083, ENGINE-SETTLE-084, ENGINE-SETTLE-085, ENGINE-SETTLE-087, ENGINE-SETTLE-088 | test | 085, 088: resumed runs, need `assemble` at 6 |
| engine: The rules version of a run (5) | ENGINE-RUN-144, ENGINE-RUN-200, ENGINE-RUN-201, ENGINE-RUN-205, ENGINE-RUN-206 | test | G6 first. 144 carries the half "6 is taken" of W6's edge lines |
| engine: A process that applies the version before (3) | ENGINE-RUN-210, ENGINE-RUN-225, ENGINE-RUN-226 | test | G6 first: four operators and eight partitions at 6 |
| engine: Assembly: `assemble` (1) | ENGINE-RUN-004 | test | G6 first (a `Manifest` of version 6) |
| engine: Start: running (2) | ENGINE-RUN-069, ENGINE-RUN-121 | test | G6 first |
| engine: Outcome: resume point (1) | ENGINE-RUN-129 | test | G6 first |

### G6

Holds all 106 world lines. Most need the same test over the set `standin` or at rules version 6; the groups marked "code" hold lists of versions or kinds that change. Evidence for two rules lines J6a holds (`RULES-WIRE-143`, `RULES-LIFE-003`).

| Leaf and section | Lines | Delivers | Shares, and who goes first |
|---|---|---|---|
| world: Parameters and refusals (18) | WORLD-005, WORLD-007, WORLD-243, WORLD-244, WORLD-303, WORLD-304, WORLD-305, WORLD-344, WORLD-345, WORLD-346, WORLD-374, WORLD-375, WORLD-376, WORLD-377, WORLD-409, WORLD-410, WORLD-411, WORLD-412 | code, test | **E6 waits for this group and for "Manifest".** Edge: 243, 244, 304, 305, 344, 374, 409 (tests take 99) |
| world: Keyed draws (3) | WORLD-202, WORLD-245, WORLD-419 | test | 245, 419: a world of 5 and one of 6 that agree otherwise have the same purchase attempts |
| world: Accounts and merchants (2) | WORLD-028, WORLD-029 | test |  |
| world: Reference model and clearings (5) | WORLD-056 (to 6), WORLD-060 (to 6), WORLD-061 (to 6), WORLD-062 (to 6), WORLD-063 (to 6) | test | all five end at 6. At 6 a clearing repeats payload bytes 0 to 15 of its request (WORLD-536 to 538) |
| world: Cardholder payments (23) | WORLD-251, WORLD-252, WORLD-253, WORLD-256, WORLD-257, WORLD-258, WORLD-259, WORLD-260, WORLD-261, WORLD-262, WORLD-263, WORLD-264, WORLD-265, WORLD-266, WORLD-267, WORLD-268, WORLD-269, WORLD-270, WORLD-271, WORLD-349, WORLD-378, WORLD-379, WORLD-387 | test | O6 first for 349 and 387 (the model's parameters) |
| world: Request limits (5) | WORLD-414, WORLD-415, WORLD-416, WORLD-417, WORLD-418 | test |  |
| world: Stream order and control records (1) | WORLD-272 | test |  |
| world: Files and durability (2) | WORLD-085, WORLD-088 | test |  |
| world: Manifest (23) | WORLD-091, WORLD-100, WORLD-216, WORLD-273, WORLD-276, WORLD-277, WORLD-279, WORLD-358, WORLD-360, WORLD-361, WORLD-381, WORLD-382, WORLD-384, WORLD-385, WORLD-386 (to 6), WORLD-423, WORLD-424, WORLD-426, WORLD-427, WORLD-429, WORLD-280, WORLD-313, WORLD-325 | code, test | **E6 waits for it.** The lines of versions 2 to 5 stand in a manifest of 6 before those of WORLD-497 to 506. Edge: 280, 313. 386 ends at 6 |
| world: The stream checker (11) | WORLD-109, WORLD-120, WORLD-281, WORLD-282, WORLD-283, WORLD-284, WORLD-285, WORLD-388, WORLD-437, WORLD-438, WORLD-312 | test | 109: every broken property, those of the new lines (W21 on) among them. Edge: 312 |
| world: Mutation: request, targets and output (9) | WORLD-132, WORLD-150, WORLD-151, WORLD-287, WORLD-289, WORLD-445, WORLD-364, WORLD-394, WORLD-447 | code, test | 287 (edge): version 6 adds the kinds 54 to 64. Edge: 132 |
| world: Mutation kinds (3) | WORLD-164, WORLD-165, WORLD-295 | code, test | 164: the lowest unknown code at 6 is 8 |
| world: Edited streams (1) | WORLD-194 | test |  |

### J6a

Holds 159 lines. For 150 of them it sets the marker only: a line gets it when the `MARKS.txt` of O6 and that of W6 or E6 each name a test at version 6 and a plant for it. Neither of the two lanes waits for the other. It writes code and tests for six proof lines and three rules lines, and proves four version-less lines (section 6).

| Leaf and section | Lines | Delivers | Shares, and who goes first |
|---|---|---|---|
| rules: WIRE: run parameters (4) | RULES-WIRE-007, RULES-WIRE-124, RULES-WIRE-141, RULES-WIRE-142 | marker | O6, and W6 or E6 as section 4 says |
| rules: WIRE: run parameters (no oracle) (2) | RULES-WIRE-143, RULES-WIRE-013 | code, test | G6 first (the defaults of `Rules::of(6)`, the line `rules_version` of the manifest), then the command line |
| rules: WIRE: time and money (3) | RULES-WIRE-017, RULES-WIRE-023, RULES-WIRE-126 | marker | O6, and W6 or E6 as section 4 says |
| rules: WIRE: identifiers (1) | RULES-WIRE-030 | marker | O6, and W6 or E6 as section 4 says |
| rules: WIRE: records (4) | RULES-WIRE-038 (to 6), RULES-WIRE-127, RULES-WIRE-039, RULES-WIRE-128 | marker | O6, and W6 or E6 as section 4 says |
| rules: WIRE: application checks (7) | RULES-WIRE-074, RULES-WIRE-076, RULES-WIRE-130, RULES-WIRE-131, RULES-WIRE-132, RULES-WIRE-133, RULES-WIRE-134 | marker | O6, and W6 or E6 as section 4 says |
| rules: WIRE: slots (8) | RULES-WIRE-102, RULES-WIRE-104, RULES-WIRE-105, RULES-WIRE-106, RULES-WIRE-148, RULES-WIRE-149, RULES-WIRE-139, RULES-WIRE-114 | marker | O6, and W6 or E6 as section 4 says |
| rules: AUTH: the clearing leg (2) | RULES-AUTH-042 (to 6), RULES-AUTH-046 (to 6) | marker | O6, and W6 or E6 as section 4 says |
| rules: AUTH: the payment leg (10) | RULES-AUTH-049, RULES-AUTH-050, RULES-AUTH-052, RULES-AUTH-053, RULES-AUTH-054, RULES-AUTH-055, RULES-AUTH-056, RULES-AUTH-057, RULES-AUTH-073, RULES-AUTH-074 | marker | O6, and W6 or E6 as section 4 says |
| rules: SETTLE: effective and ignored TICKs (1) | RULES-SETTLE-009 | marker | O6, and W6 or E6 as section 4 says |
| rules: SETTLE: window close (2) | RULES-SETTLE-017, RULES-SETTLE-018 | marker | O6, and W6 or E6 as section 4 says |
| rules: SETTLE: the confirm rule (1) | RULES-SETTLE-031 (to 6) | marker | O6, and W6 or E6 as section 4 says |
| rules: SETTLE: the post rule (11) | RULES-SETTLE-036 (to 6), RULES-SETTLE-037 (to 6), RULES-SETTLE-038 (to 6), RULES-SETTLE-039, RULES-SETTLE-040 (to 6), RULES-SETTLE-056, RULES-SETTLE-046 (to 6), RULES-SETTLE-047 (to 6), RULES-SETTLE-049, RULES-SETTLE-057, RULES-SETTLE-058 | marker | O6, and W6 or E6 as section 4 says |
| rules: SETTLE: the credit of payments (8) | RULES-SETTLE-060, RULES-SETTLE-061, RULES-SETTLE-062, RULES-SETTLE-063, RULES-SETTLE-064, RULES-SETTLE-065, RULES-SETTLE-092, RULES-SETTLE-093 | marker | O6, and W6 or E6 as section 4 says |
| rules: SETTLE: the late fee (9) | RULES-SETTLE-069, RULES-SETTLE-070, RULES-SETTLE-071, RULES-SETTLE-072, RULES-SETTLE-073, RULES-SETTLE-074, RULES-SETTLE-075, RULES-SETTLE-076, RULES-SETTLE-091 | marker | O6, and W6 or E6 as section 4 says |
| rules: SETTLE: open-to-buy (2) | RULES-SETTLE-050, RULES-SETTLE-066 | marker | O6, and W6 or E6 as section 4 says |
| rules: STMT: cycle close (3) | RULES-STMT-005, RULES-STMT-008, RULES-STMT-015 | marker | O6, and W6 or E6 as section 4 says |
| rules: STMT: statement content (2) | RULES-STMT-020, RULES-STMT-027 (to 6) | marker | O6, and W6 or E6 as section 4 says |
| rules: STMT: payments and the minimum payment on a statement (13) | RULES-STMT-036, RULES-STMT-037, RULES-STMT-040, RULES-STMT-041, RULES-STMT-042, RULES-STMT-043, RULES-STMT-044, RULES-STMT-057, RULES-STMT-058, RULES-STMT-059, RULES-STMT-060, RULES-STMT-061, RULES-STMT-062 | marker | O6, and W6 or E6 as section 4 says |
| rules: STMT: due test (7) | RULES-STMT-045, RULES-STMT-046, RULES-STMT-047, RULES-STMT-048, RULES-STMT-049, RULES-STMT-050, RULES-STMT-052 | marker | O6, and W6 or E6 as section 4 says |
| approval-life: LIFE: run parameter (1) | RULES-LIFE-001 | marker | O6, and W6 or E6 as section 4 says |
| approval-life: LIFE: run parameter (no oracle) (1) | RULES-LIFE-003 | code, test | G6 first (the defaults of `Rules::of(6)`, the line `rules_version` of the manifest), then the command line |
| approval-life: LIFE: the APPROVAL slot (2) | RULES-LIFE-007 (to 6), RULES-LIFE-008 | marker | O6, and W6 or E6 as section 4 says |
| approval-life: LIFE: the expiry rule (12) | RULES-LIFE-009 (to 6), RULES-LIFE-010 (to 6), RULES-LIFE-011, RULES-LIFE-012, RULES-LIFE-013, RULES-LIFE-014, RULES-LIFE-015, RULES-LIFE-016, RULES-LIFE-017 (to 6), RULES-LIFE-018, RULES-LIFE-019, RULES-LIFE-020 | marker | O6, and W6 or E6 as section 4 says |
| approval-life: LIFE: a clearing after the expiry (4) | RULES-LIFE-021 (to 6), RULES-LIFE-022, RULES-LIFE-023 (to 6), RULES-LIFE-024 | marker | O6, and W6 or E6 as section 4 says |
| approval-life: LIFE: what does not change (2) | RULES-LIFE-025 (to 6), RULES-LIFE-026 (to 6) | marker | O6, and W6 or E6 as section 4 says |
| mid-year-rule: LIMIT: run parameters and earlier versions (1) | RULES-LIMIT-003 | marker | O6, and W6 or E6 as section 4 says |
| mid-year-rule: LIMIT: the record `LIMIT_SET` (6) | RULES-LIMIT-004, RULES-LIMIT-005, RULES-LIMIT-007, RULES-LIMIT-008, RULES-LIMIT-009, RULES-LIMIT-010 | marker | O6, and W6 or E6 as section 4 says |
| mid-year-rule: LIMIT: slots and codes (1) | RULES-LIMIT-015 | marker | O6, and W6 or E6 as section 4 says |
| mid-year-rule: LIMIT: setting the limit (4) | RULES-LIMIT-016, RULES-LIMIT-017, RULES-LIMIT-018, RULES-LIMIT-019 | marker | O6, and W6 or E6 as section 4 says |
| mid-year-rule: LIMIT: the limit test (8) | RULES-LIMIT-020, RULES-LIMIT-021, RULES-LIMIT-022, RULES-LIMIT-023, RULES-LIMIT-024, RULES-LIMIT-025, RULES-LIMIT-026, RULES-LIMIT-027 | marker | O6, and W6 or E6 as section 4 says |
| mid-year-rule: LIMIT: the decision (7) | RULES-LIMIT-028, RULES-LIMIT-029, RULES-LIMIT-030, RULES-LIMIT-031, RULES-LIMIT-033, RULES-LIMIT-034, RULES-LIMIT-035 | marker | O6, and W6 or E6 as section 4 says |
| mid-year-rule: LIMIT: settlement (4) | RULES-LIMIT-038, RULES-LIMIT-039, RULES-LIMIT-040, RULES-LIMIT-041 | marker | O6, and W6 or E6 as section 4 says |
| proof: 1. Commands, run directory, digest and the checks of `run` / Commands (5) | PROOF-575, PROOF-577, PROOF-646, PROOF-004, PROOF-666 | code, test | W6 and G6 first; 577 and 666 are edge lines |
| proof: 1. Commands, run directory, digest and the checks of `run` / What `run` checks (1) | PROOF-050 | test | G6, E6 first |

### C6

Holds 41 lines: 20 proof lines on what the checker evaluates, 15 on the output of `run` and `report`, 6 rules lines. Evidence for the 23 invariant lines J6b holds. `FOLLOWED = 6` is the code all its checker lines wait for.

| Leaf and section | Lines | Delivers | Shares, and who goes first |
|---|---|---|---|
| rules: STMT: payments and the minimum payment on a statement (3) | RULES-STMT-063, RULES-STMT-064, RULES-STMT-103 | test | `report statements` over a run of version 6; bind no oracle |
| rules: INV: scope and consequences (3) | RULES-INV-019, RULES-INV-020, RULES-INV-021 | code, test | bind the checker alone |
| proof: 1. Commands, run directory, digest and the checks of `run` / Commands (2) | PROOF-579, PROOF-580 | test | J6a first (a run of version 6 to report) |
| proof: 1. Commands, run directory, digest and the checks of `run` / Digest (4) | PROOF-582, PROOF-583, PROOF-584, PROOF-585 | test | J6a first (a run of version 6). The sums of `payments`, `minimums` are worked out by hand |
| proof: 3. Topology, invariants, oracle, determinism / Invariants (10) | PROOF-175, PROOF-586, PROOF-587, PROOF-588, PROOF-589, PROOF-590, PROOF-591, PROOF-644, PROOF-176, PROOF-182 | code, test | J6a first (a run of version 6 to judge). The code is `FOLLOWED = 6`, once for all of them; PROOF-590 also needs the kind table of W6 |
| proof: 7. The late fee (rules version 3) / Commands and texts (4) | PROOF-1052, PROOF-1053, PROOF-1170, PROOF-1055 | test | J6a first (a run of version 6 to report) |
| proof: 7. The late fee (rules version 3) / Invariants (3) | PROOF-1056, PROOF-1171, PROOF-1174 | code, test | J6a first (a run of version 6 to judge). The code is `FOLLOWED = 6`, once for all of them |
| proof: 8. The expiry of an approval (rules version 4) / Commands and texts (2) | PROOF-1194, PROOF-1196 | test | J6a first (a run of version 6 to report) |
| proof: 8. The expiry of an approval (rules version 4) / The invariants (3) | PROOF-1197, PROOF-1198, PROOF-1200 | code, test | J6a first (a run of version 6 to judge). The code is `FOLLOWED = 6`, once for all of them |
| proof: 9. The request limit and the change of version (rules version 5) / Commands and texts (3) | PROOF-1240, PROOF-1242, PROOF-1243 | test | J6a first (a run of version 6 to report) |
| proof: 9. The request limit and the change of version (rules version 5) / The invariants (4) | PROOF-1270, PROOF-1271, PROOF-1272, PROOF-1278 | code, test | J6a first (a run of version 6 to judge). The code is `FOLLOWED = 6`, once for all of them |

### X6

Holds four lines. `PROOF-1362` of its new lines (versions 5 and 6 over the same records, each program by itself) is the comparison that shows the old rules unchanged at 6; it is the cross-check of the 150 two-program lines, not the evidence of any one of them.

| Leaf and section | Lines | Delivers | Shares, and who goes first |
|---|---|---|---|
| proof: 4. Fixtures and coverage floor (1) | PROOF-639 | test |  |
| proof: 7. The late fee (rules version 3) / Interface of the oracle and comparison (2) | PROOF-1068, PROOF-1177 | test | O6 first (`Params`) |
| proof: 8. The expiry of an approval (rules version 4) / The oracle and the expiry cases (1) | PROOF-1234 | test | O6 first |

### J6b

Holds the 23 invariant lines of the rules leaf, marker only, and seven version-less ones (section 6).

| Leaf and section | Lines | Delivers | Shares, and who goes first |
|---|---|---|---|
| rules: INV: invariants V1 to V25 (13) | RULES-INV-002, RULES-INV-003, RULES-INV-004, RULES-INV-009 (to 6), RULES-INV-013, RULES-INV-014, RULES-INV-030, RULES-INV-031, RULES-INV-032, RULES-INV-033, RULES-INV-034, RULES-INV-036, RULES-INV-037 | marker | C6 first: the checker evaluates the invariant on an image of version 6 and reports a planted violation. Then the cases show it evaluated on a stream of version 6 |
| approval-life: LIFE: invariants (5) | RULES-LIFE-028 (to 6), RULES-LIFE-029, RULES-LIFE-030 (to 6), RULES-LIFE-032, RULES-LIFE-033 | marker | C6 first: the checker evaluates the invariant on an image of version 6 and reports a planted violation. Then the cases show it evaluated on a stream of version 6 |
| mid-year-rule: LIMIT: invariants (5) | RULES-LIMIT-043, RULES-LIMIT-044, RULES-LIMIT-045, RULES-LIMIT-046, RULES-LIMIT-047 | marker | C6 first: the checker evaluates the invariant on an image of version 6 and reports a planted violation. Then the cases show it evaluated on a stream of version 6 |

### S6

Holds six lines.

| Leaf and section | Lines | Delivers | Shares, and who goes first |
|---|---|---|---|
| proof: 2. Kill schedule / Probe (1) | PROOF-435 | test |  |
| proof: 2. Kill schedule / From seed to plan (2) | PROOF-083, PROOF-088 | test |  |
| proof: 6. Lost writes, external kills, mutants, measurements, evidence, tiers / Measurements (1) | PROOF-397 | code, test, measurement | last, alone |
| proof: 6. Lost writes, external kills, mutants, measurements, evidence, tiers / Evidence files (1) | PROOF-642 | test |  |
| proof: 9. The request limit and the change of version (rules version 5) / Topology (1) | PROOF-1253 | test |  |

### Z6

Holds none.

## 4. The rules lines, one by one

183 lines. "oracle": O6 shows the line on the oracle at `R` = 6. "pipeline or world": the lane that shows it on the pipeline (W6, E6), or G6 where the maker of the manifest is the program bound. "checker, report, command": the lane whose program proves or prints it. "marker": the lane the line stands in. "to": the last version the line covers ("later": see its text). A dash: nothing is asked of that side.

| Line | What it asks for | oracle | pipeline or world | checker, report, command | marker | to |
|---|---|---|---|---|---|---|
| RULES-WIRE-007 | refusal when `slot_count` is above `2^32 − 1` | O6 | W6 | - | J6a | 8 |
| RULES-WIRE-124 | refusal of an unknown rules version (edge) | O6 | W6 | - | J6a | 21 |
| RULES-WIRE-141 | refusal of `LATE_FEE_FIRST` above 65,535 | O6 | W6 | - | J6a | no end |
| RULES-WIRE-142 | refusal of `LATE_FEE_REPEAT` above 65,535 | O6 | W6 | - | J6a | no end |
| RULES-WIRE-143 | default late fees in a manifest that is made | - | G6 | J6a | J6a | no end |
| RULES-WIRE-013 | the version a manifest, a report or the output records | - | W6 | J6a | J6a | 21 |
| RULES-WIRE-017 | two streams that differ in one timestamp | O6 | E6 | - | J6a | 10 |
| RULES-WIRE-023 | range of a sum | O6 | E6 | - | J6a | later |
| RULES-WIRE-126 | range of a sum | O6 | E6 | - | J6a | 14 |
| RULES-WIRE-030 | `slot_count` | O6 | W6 | - | J6a | 8 |
| RULES-WIRE-038 | kind and payload of a record | O6 | W6 | - | J6a | 6 |
| RULES-WIRE-127 | kind and payload of a record | O6 | W6 | - | J6a | 14 |
| RULES-WIRE-039 | kind and payload of a record | O6 | W6 | - | J6a | 7 |
| RULES-WIRE-128 | kind and payload of a record | O6 | W6 | - | J6a | no end |
| RULES-WIRE-074 | dead letter with reason 11 | O6 | E6 | - | J6a | 11 |
| RULES-WIRE-076 | dead letter with reason 11 | O6 | E6 | - | J6a | 7 |
| RULES-WIRE-130 | dead letter with reason 11 | O6 | E6 | - | J6a | 14 |
| RULES-WIRE-131 | dead letter with reason 11 | O6 | E6 | - | J6a | 14 |
| RULES-WIRE-132 | dead letter with reason 11 | O6 | E6 | - | J6a | 14 |
| RULES-WIRE-133 | dead letter with reason 11 | O6 | E6 | - | J6a | no end |
| RULES-WIRE-134 | acceptance of a `PAYMENT` | O6 | E6 | - | J6a | 14 |
| RULES-WIRE-102 | layout of a slot | O6 | W6 | - | J6a | 16 |
| RULES-WIRE-104 | layout of a slot | O6 | W6 | - | J6a | 7 |
| RULES-WIRE-105 | layout of a slot | O6 | W6 | - | J6a | 7 |
| RULES-WIRE-106 | layout of a slot | O6 | W6 | - | J6a | 9 |
| RULES-WIRE-148 | the `u48` at LEDGER byte 32 | O6 | W6 | - | J6a | 14 |
| RULES-WIRE-149 | bits of `payments_owed` | O6 | E6 | - | J6a | 14 |
| RULES-WIRE-139 | layout of a slot | O6 | W6 | - | J6a | 7 |
| RULES-WIRE-114 | bytes changed only at a TICK | O6 | E6 | - | J6a | no end |
| RULES-AUTH-042 | APPROVAL bytes at a `CLEARING` | O6 | E6 | - | J6a | 6 |
| RULES-AUTH-046 | APPROVAL bytes at a `CLEARING` | O6 | E6 | - | J6a | 6 |
| RULES-AUTH-049 | LEDGER bytes at a `PAYMENT` | O6 | E6 | - | J6a | 14 |
| RULES-AUTH-050 | LEDGER bytes at a `PAYMENT` | O6 | E6 | - | J6a | 14 |
| RULES-AUTH-052 | nothing to egress for a `PAYMENT` | O6 | E6 | - | J6a | no end |
| RULES-AUTH-053 | LEDGER bytes at a `PAYMENT` | O6 | E6 | - | J6a | 14 |
| RULES-AUTH-054 | LEDGER bytes at a `PAYMENT` | O6 | E6 | - | J6a | no end |
| RULES-AUTH-055 | LEDGER bytes at a `PAYMENT` | O6 | E6 | - | J6a | 14 |
| RULES-AUTH-056 | LEDGER bytes at a `PAYMENT` | O6 | E6 | - | J6a | 14 |
| RULES-AUTH-057 | LEDGER bytes at a `PAYMENT` | O6 | E6 | - | J6a | 14 |
| RULES-AUTH-073 | LEDGER bytes at a `PAYMENT` | O6 | E6 | - | J6a | 14 |
| RULES-AUTH-074 | LEDGER bytes at a `PAYMENT` | O6 | E6 | - | J6a | 14 |
| RULES-SETTLE-009 | order of a step | O6 | E6 | - | J6a | no end |
| RULES-SETTLE-017 | `recon_breaks` at a step | O6 | E6 | - | J6a | 16 |
| RULES-SETTLE-018 | `recon_breaks` at a step | O6 | E6 | - | J6a | 16 |
| RULES-SETTLE-031 | a cleared approval stays as it is | O6 | E6 | - | J6a | 6 |
| RULES-SETTLE-036 | slot bytes when a clearing is posted | O6 | E6 | - | J6a | 6 |
| RULES-SETTLE-037 | slot bytes when a clearing is posted | O6 | E6 | - | J6a | 6 |
| RULES-SETTLE-038 | slot bytes when a clearing is posted | O6 | E6 | - | J6a | 6 |
| RULES-SETTLE-039 | slot bytes when a clearing is posted | O6 | E6 | - | J6a | 12 |
| RULES-SETTLE-040 | slot bytes when a clearing is posted | O6 | E6 | - | J6a | 6 |
| RULES-SETTLE-056 | slot bytes when a clearing is posted | O6 | E6 | - | J6a | 12 |
| RULES-SETTLE-046 | slot bytes when a clearing is posted | O6 | E6 | - | J6a | 6 |
| RULES-SETTLE-047 | slot bytes when a clearing is posted | O6 | E6 | - | J6a | 6 |
| RULES-SETTLE-049 | slot bytes when a clearing is posted | O6 | E6 | - | J6a | 8 |
| RULES-SETTLE-057 | slot bytes when a clearing is posted | O6 | E6 | - | J6a | no end |
| RULES-SETTLE-058 | slot bytes when a clearing is posted | O6 | E6 | - | J6a | no end |
| RULES-SETTLE-060 | LEDGER bytes when payments are credited | O6 | E6 | - | J6a | 14 |
| RULES-SETTLE-061 | LEDGER bytes when payments are credited | O6 | E6 | - | J6a | 14 |
| RULES-SETTLE-062 | LEDGER bytes when payments are credited | O6 | E6 | - | J6a | 14 |
| RULES-SETTLE-063 | LEDGER bytes when payments are credited | O6 | E6 | - | J6a | 14 |
| RULES-SETTLE-064 | LEDGER bytes when payments are credited | O6 | E6 | - | J6a | 14 |
| RULES-SETTLE-065 | a `PAYMENT` changes no balance before the TICK | O6 | E6 | - | J6a | no end |
| RULES-SETTLE-092 | LEDGER bytes when payments are credited | O6 | E6 | - | J6a | 14 |
| RULES-SETTLE-093 | LEDGER bytes when payments are credited | O6 | E6 | - | J6a | 14 |
| RULES-SETTLE-069 | late fee at a failed due test | O6 | E6 | - | J6a | 8 |
| RULES-SETTLE-070 | late fee at a failed due test | O6 | E6 | - | J6a | 8 |
| RULES-SETTLE-071 | late fee at a failed due test | O6 | E6 | - | J6a | 8 |
| RULES-SETTLE-072 | late fee at a failed due test | O6 | E6 | - | J6a | 8 |
| RULES-SETTLE-073 | late fee at a failed due test | O6 | E6 | - | J6a | 10 |
| RULES-SETTLE-074 | late fee at a failed due test | O6 | E6 | - | J6a | no end |
| RULES-SETTLE-075 | late fee at a failed due test | O6 | E6 | - | J6a | no end |
| RULES-SETTLE-076 | late fee at a failed due test | O6 | E6 | - | J6a | no end |
| RULES-SETTLE-091 | late fee at a failed due test | O6 | E6 | - | J6a | no end |
| RULES-SETTLE-050 | `open_to_buy` after a step | O6 | E6 | - | J6a | 14 |
| RULES-SETTLE-066 | `open_to_buy` after a step | O6 | E6 | - | J6a | 14 |
| RULES-STMT-005 | cycle close on a closed day | O6 | E6 | - | J6a | 17 |
| RULES-STMT-008 | cycle close on a closed day | O6 | E6 | - | J6a | 17 |
| RULES-STMT-015 | cycle close on a closed day | O6 | E6 | - | J6a | 7 |
| RULES-STMT-020 | STATEMENT bytes at a cycle close | O6 | E6 | - | J6a | 7 |
| RULES-STMT-027 | STATEMENT bytes at a cycle close | O6 | E6 | - | J6a | 6 |
| RULES-STMT-036 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | no end |
| RULES-STMT-037 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | no end |
| RULES-STMT-040 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | 7 |
| RULES-STMT-041 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | no end |
| RULES-STMT-042 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | no end |
| RULES-STMT-043 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | no end |
| RULES-STMT-044 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | no end |
| RULES-STMT-057 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | no end |
| RULES-STMT-058 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | no end |
| RULES-STMT-059 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | 7 |
| RULES-STMT-060 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | 7 |
| RULES-STMT-061 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | no end |
| RULES-STMT-062 | STATEMENT and LEDGER bytes at a cycle close | O6 | E6 | - | J6a | no end |
| RULES-STMT-063 | a statement shown as text: fees of the period | - | - | C6 | C6 | no end |
| RULES-STMT-064 | a statement shown as text: fees of the year | - | - | C6 | C6 | no end |
| RULES-STMT-103 | a statement shown as text: the late fee that may come | - | - | C6 | C6 | no end |
| RULES-STMT-045 | `past_due` at a due test | O6 | E6 | - | J6a | 8 |
| RULES-STMT-046 | `past_due` at a due test | O6 | E6 | - | J6a | 10 |
| RULES-STMT-047 | `past_due` at a due test | O6 | E6 | - | J6a | no end |
| RULES-STMT-048 | `past_due` at a due test | O6 | E6 | - | J6a | no end |
| RULES-STMT-049 | `past_due` at a due test | O6 | E6 | - | J6a | no end |
| RULES-STMT-050 | `past_due` at a due test | O6 | E6 | - | J6a | no end |
| RULES-STMT-052 | `past_due` at a due test | O6 | E6 | - | J6a | no end |
| RULES-INV-002 | relation at every barrier | O6 | - | C6 | J6b | 7 |
| RULES-INV-003 | relation at every barrier | O6 | - | C6 | J6b | 7 |
| RULES-INV-004 | relation at every barrier | O6 | - | C6 | J6b | 8 |
| RULES-INV-009 | relation at every barrier | - | - | C6 | J6b | 6 |
| RULES-INV-013 | relation at every barrier | - | W6 | C6 | J6b | 7 |
| RULES-INV-014 | relation at every barrier | - | - | C6 | J6b | 14 |
| RULES-INV-030 | relation at every barrier | O6 | - | C6 | J6b | 7 |
| RULES-INV-031 | relation at every barrier | O6 | - | C6 | J6b | 7 |
| RULES-INV-032 | relation at every barrier | O6 | - | C6 | J6b | 14 |
| RULES-INV-033 | relation at every barrier | O6 | - | C6 | J6b | 14 |
| RULES-INV-034 | relation at every barrier | O6 | - | C6 | J6b | no end |
| RULES-INV-036 | relation at every barrier | O6 | - | C6 | J6b | 8 |
| RULES-INV-037 | relation at every barrier | O6 | - | C6 | J6b | 8 |
| RULES-INV-019 | V21 at a barrier that is not clean | - | - | C6 | C6 | no end |
| RULES-INV-020 | a table judged without its stream | - | - | C6 | C6 | no end |
| RULES-INV-021 | V22 from the ingress | - | - | C6 | C6 | 14 |
| RULES-LIFE-001 | refusal of `HOLD_DAYS` outside its range | O6 | W6 | - | J6a | no end |
| RULES-LIFE-003 | default of `HOLD_DAYS` in a manifest that is made | - | G6 | J6a | J6a | no end |
| RULES-LIFE-004 | refusal of a manifest without `hold_days` | - | E6 | - | E6 | no end |
| RULES-LIFE-007 | values of `state` and `flags` | O6 | W6 | - | J6a | 6 |
| RULES-LIFE-008 | values of `state` and `flags` | O6 | W6 | - | J6a | 12 |
| RULES-LIFE-009 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | 6 |
| RULES-LIFE-010 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | 6 |
| RULES-LIFE-011 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | no end |
| RULES-LIFE-012 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | no end |
| RULES-LIFE-013 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | no end |
| RULES-LIFE-014 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | no end |
| RULES-LIFE-015 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | no end |
| RULES-LIFE-016 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | no end |
| RULES-LIFE-017 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | 6 |
| RULES-LIFE-018 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | no end |
| RULES-LIFE-019 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | no end |
| RULES-LIFE-020 | slot bytes after a step that closes a day | O6 | E6 | - | J6a | no end |
| RULES-LIFE-021 | slot bytes when a clearing is posted after the expiry | O6 | E6 | - | J6a | 6 |
| RULES-LIFE-022 | slot bytes when a clearing is posted after the expiry | O6 | E6 | - | J6a | no end |
| RULES-LIFE-023 | slot bytes when a clearing is posted after the expiry | O6 | E6 | - | J6a | 6 |
| RULES-LIFE-024 | slot bytes when a clearing is posted after the expiry | O6 | E6 | - | J6a | no end |
| RULES-LIFE-025 | bytes a step leaves as they are | O6 | E6 | - | J6a | 6 |
| RULES-LIFE-026 | bytes a step leaves as they are | O6 | E6 | - | J6a | 6 |
| RULES-LIFE-028 | relation at every barrier | O6 | E6 | C6 | J6b | 6 |
| RULES-LIFE-029 | relation at every barrier | O6 | E6 | C6 | J6b | 12 |
| RULES-LIFE-030 | relation at every barrier | O6 | E6 | C6 | J6b | 6 |
| RULES-LIFE-032 | relation at every barrier | O6 | E6 | C6 | J6b | 12 |
| RULES-LIFE-033 | relation at every barrier | O6 | E6 | C6 | J6b | 12 |
| RULES-LIMIT-003 | two streams with equal output | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-004 | kind 6 is a `LIMIT_SET` | O6 | W6 | - | J6a | no end |
| RULES-LIMIT-005 | payload of a `LIMIT_SET` | O6 | W6 | - | J6a | no end |
| RULES-LIMIT-007 | kind 6: acceptance and dead letter | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-008 | kind 6: acceptance and dead letter | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-009 | kind 6: acceptance and dead letter | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-010 | acceptance of a `LIMIT_SET` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-015 | bytes never written | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-016 | AUTH bytes at a `LIMIT_SET` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-017 | AUTH bytes at a `LIMIT_SET` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-018 | AUTH bytes at a `LIMIT_SET` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-019 | AUTH bytes at a `LIMIT_SET` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-020 | AUTH bytes 42 to 45 at an `AUTH_DECIDE` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-021 | AUTH bytes 42 to 45 at an `AUTH_DECIDE` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-022 | AUTH bytes 42 to 45 at an `AUTH_DECIDE` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-023 | AUTH bytes 42 to 45 at an `AUTH_DECIDE` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-024 | AUTH bytes 42 to 45 at an `AUTH_DECIDE` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-025 | AUTH bytes 42 to 45 at an `AUTH_DECIDE` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-026 | AUTH bytes 42 to 45 at an `AUTH_DECIDE` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-027 | AUTH bytes 42 to 45 at an `AUTH_DECIDE` | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-028 | response code and egress of a request | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-029 | response code and egress of a request | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-030 | response code and egress of a request | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-031 | response code and egress of a request | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-033 | response code and egress of a request | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-034 | response code and egress of a request | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-035 | response code and egress of a request | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-038 | `APPROVAL.response` 5 at the window close | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-039 | slot bytes at a step | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-040 | slot bytes at a step | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-041 | slot bytes at a step | O6 | E6 | - | J6a | no end |
| RULES-LIMIT-043 | relation at every barrier | O6 | E6 | C6 | J6b | no end |
| RULES-LIMIT-044 | relation at every barrier | O6 | E6 | C6 | J6b | no end |
| RULES-LIMIT-045 | relation at every barrier | O6 | E6 | C6 | J6b | no end |
| RULES-LIMIT-046 | relation at every barrier | O6 | E6 | C6 | J6b | no end |
| RULES-LIMIT-047 | relation at every barrier | O6 | E6 | C6 | J6b | no end |

Three things the table does not show:

- **The invariant rows with a dash under "pipeline or world"** ask nothing of E6 beyond a table that satisfies them; its own tests do not cite them today.
- **`RULES-LIFE-007`, `RULES-LIFE-008`, `RULES-WIRE-023`, `RULES-WIRE-126`, `RULES-WIRE-148`** are cited both in `src/wire` and in the tests of settlement. W6 proves the encoding or the layout; E6's tests of the step at `R` = 6 lean on it.
- **`RULES-WIRE-124`** and the other edge lines are proved at 6 by two tests together: an unknown version (99) is refused, and 6 is taken.

## 5. The proof lines, one by one

56 lines. "before it": lanes whose work the line needs.

| Line | What it asks for | lane | before it | Delivers | to |
|---|---|---|---|---|---|
| PROOF-575 | `--rules-version` 1 to 18, 20, 21 gives a stream of that version | J6a | W6, G6 | code, test: 6 is taken; with PROOF-1318 | 21 |
| PROOF-577 | any other `--rules-version` exits 64 (edge) | J6a | W6 | code, test: 99 is the refused value; 6 no longer | 21 |
| PROOF-646 | `--rules-version` beside a directory whose manifest has another stream: `CARD-E-STREAM-DIFFERS` | J6a | G6 | test | 21 |
| PROOF-004 | the default directory name hashes the parameter lines of the manifest, `rules_version` among them | J6a | G6 (manifest of 6) | test | no end |
| PROOF-579 | `report statements`: payments and minimum payment on each line | C6 | J6a | test over a run of version 6 | no end |
| PROOF-580 | `report statements`: the word `PAST_DUE` | C6 | J6a | test over a run of version 6 | no end |
| PROOF-666 | a manifest with its own hash and an unknown version: `CARD-E-MANIFEST` in `run`, `compare`, `report`, `check` (edge) | J6a | W6, G6 (`is_followed`) | code, test: 99 refused, 6 read | 21 |
| PROOF-582 | `run` prints the line `rules` | C6 | J6a | test | no end |
| PROOF-583 | `run` prints the line `payments` (lower than 15) | C6 | J6a | test, sums worked out by hand | 14 |
| PROOF-584 | `run` prints the line `minimums` | C6 | J6a | test, sums worked out by hand | no end |
| PROOF-585 | the digest is computed as for version 1 | C6 | J6a | test; the digest of `standin` that J6a hands on is its first use | no end |
| PROOF-050 | `run` gives `start` the expected values of the manifest (20 or lower) | J6a | G6, E6 | test | 20 |
| PROOF-435 | the calls the probe sees at a restore with two images, one, none (20 or lower) | S6 | J6b | test: a restore of a run of version 6 | 20 |
| PROOF-083 | the kill schedule maps `d0 mod 16` to the kill class (20 or lower) | S6 | J6b | test: a kill plan over a stream of version 6 | 20 |
| PROOF-088 | the index of a `restore` kill (20 or lower) | S6 | J6b | test: a kill plan over a stream of version 6 | 20 |
| PROOF-175 | V14 to V16 evaluated at a clean barrier (V14 lower than 15) | C6 | J6a | code (`FOLLOWED = 6`), test | 14 |
| PROOF-586 | V19 and V20 evaluated | C6 | J6a | code, test | 14 |
| PROOF-587 | V21 evaluated at a clean barrier | C6 | J6a | code, test | 14 |
| PROOF-588 | V21 skipped at a barrier that is not clean | C6 | J6a | code, test | 14 |
| PROOF-589 | V22 from the accepted `PAYMENT` records of the ingress | C6 | J6a | code, test | 14 |
| PROOF-590 | which `PAYMENT` the checker takes as accepted: the checks of rules §3.3 and §3.4 for the version of the manifest | C6 | W6 (kind table at 6), J6a | code, test: at 6 kind 5 is still a `PAYMENT`, kind 7 is none | later |
| PROOF-591 | V21 and V22 skipped outside a run directory | C6 | J6a | code, test | 14 |
| PROOF-644 | V23 evaluated with V18 between two images | C6 | J6a | code, test | no end |
| PROOF-176 | V14 to V16 skipped at a barrier that is not clean | C6 | J6a | code, test | 14 |
| PROOF-182 | V14 to V17 skipped for an image outside a run directory | C6 | J6a | code, test | 14 |
| PROOF-206 | `Model::new` returns a model for accepted values; from 6 on the four stand-in parameters are among them | O6 | - | code (`Params` has four more fields), test; with PROOF-1353 | no end |
| PROOF-597 | `Model::new` refuses every other rules version (edge) | O6 | - | code (`oracle/src/plan.rs:47` says `1..=5`), test: 7 and 99 refused, 6 taken | 21 |
| PROOF-639 | no fixture of version 2 or higher has committed goldens, none of 3 or higher committed texts | X6 | J6a | test: holds for `standin` and the fixtures of PROOF-1326 to 1329 | no end |
| PROOF-397 | `measure` reports as P6 the latency of late and of timely decisions of `standin` | S6 | J6b | code, test, then the measurement alone on a quiet machine (P6: last) | 6 |
| PROOF-642 | `measure --results` writes the rules version where it is 2 or higher | S6 | J6b | test at 6 | no end |
| PROOF-1052 | `report statements`: `late fee` | C6 | J6a | test over a run of version 6 | no end |
| PROOF-1053 | `report statements`: `fees this year` | C6 | J6a | test over a run of version 6 | no end |
| PROOF-1170 | `report statements`: `late fee up to` | C6 | J6a | test over a run of version 6 | no end |
| PROOF-1055 | `run` prints the line `fees` | C6 | J6a | test, sums worked out by hand | no end |
| PROOF-1056 | V24 and V25 evaluated | C6 | J6a | code, test | 14 |
| PROOF-1171 | V22 with overtaken payments and the bits of `payments_owed` | C6 | J6a | code, test | 14 |
| PROOF-1174 | V21 reports nothing for a slot with `payments_window` 0 and `payments_owed` not 0 | C6 | J6a | code, test | 14 |
| PROOF-1065 | `Model::new` refuses a late fee above 65,535, the first of the two | O6 | - | test at 6 | no end |
| PROOF-1067 | `Model::last_statement`: the minimum payment with the late fee | O6 | - | test at 6 | no end |
| PROOF-1068 | `compare` gives the model the late fees of the manifest | X6 | O6, J6a | test at 6 | no end |
| PROOF-1177 | `compare` names `payments_window` or `payments_owed` for a difference in LEDGER bytes 32 to 37 | X6 | J6a | test at 6 | 14 |
| PROOF-1194 | `run` prints `EXPIRED` on the line `states` and `AFTER_END` on the line `flags` (4 to 12) | C6 | J6a | test at 6 | 12 |
| PROOF-1196 | `report statements` at 4 to 7 prints as at 3 (ends at 7) | C6 | J6a | test at 6 | 7 |
| PROOF-1197 | V26 evaluated; V27 at 4, 5 and 6; V28 at 4 and 5 only | C6 | J6a | code, test: at 6 this line asks for V26 and V27; V28 at 6 is PROOF-1345 | no end |
| PROOF-1198 | V29 and V30 evaluated with V18 | C6 | J6a | code, test | no end |
| PROOF-1200 | V29 and V30 named as skipped without an earlier image | C6 | J6a | code, test | no end |
| PROOF-1205 | `Model::new` refuses `hold_days` outside its range | O6 | - | test at 6 | no end |
| PROOF-1234 | `compare` gives the model the `hold_days` of the manifest | X6 | O6, J6a | test at 6 | no end |
| PROOF-1240 | `run` prints `DECLINED_LIMIT` on the line `responses` | C6 | J6a | test at 6; PROOF-1321 puts the two new names after it | no end |
| PROOF-1242 | `report statements` at 5, 6 and 7 prints as at 4 (ends at 7) | C6 | J6a | test at 6 | 7 |
| PROOF-1243 | `report decisions` prints code 5 as `DECLINED_LIMIT` | C6 | J6a | test at 6; with PROOF-1322 | no end |
| PROOF-1253 | a planned life takes its partition from the eight of four operators | S6 | J6b | test: a kill plan over a stream of version 6 | no end |
| PROOF-1270 | VL1 to VL3 evaluated | C6 | J6a | code, test | no end |
| PROOF-1271 | VL4 evaluated with V18 | C6 | J6a | code, test | no end |
| PROOF-1272 | VL5 from the accepted records before the barrier | C6 | J6a | code, test | no end |
| PROOF-1278 | VL4 and VL5 named as skipped | C6 | J6a | code, test | no end |

## 6. Lines that are `[x]`, name no version, and are reached by version 6

47 lines: the 25 of finding 3 of `T6/READER.md` that are still `[x]`, 20 of the 23 the author lists under "Not opened, but false for a time" in `T6/REOPENED.md` (two of the 23 are among the 25, one names a version), and two found while this page was made (`PROOF-216`, `WORLD-052`). "stays": the line stays `[x]`, and the lane proves it again at version 6 with a test and a plant and says so in its `MARKS.txt`; if it cannot, it reports the line and the joining lane opens it.

| Line | lane | Marker | before it | What is shown at version 6 |
|---|---|---|---|---|
| ENGINE-OPS-023 | E6 | stays | - | `DROP` for a request the network declined (code 7) and for a repeat; rules §5.2 now also has the approval by the network, which is emitted |
| ENGINE-OPS-059 | E6 | stays | W6 | a `LIMIT_SET` that passes the checks of rules §3.4 for `R` = 6 sets the limit as at 5 |
| ENGINE-TICK-005 | E6 | stays | - | rules §6.3 at 6: an approval with `response` 6 is confirmed only when advised; every other due approval as before, also one no record of the process addressed |
| ENGINE-RUN-147 | E6 | stays | G6 | an image of a run at 5 is foreign under the manifest of 6 of the same `ingress.bin`, and the other way round |
| WORLD-017 | G6 | stays | - | the concerns 14 to 16 of world §3.1, by number, key and draw order |
| WORLD-052 | G6 | stays | O6 | the model the generator runs is built with the four stand-in parameters of the set (with WORLD-349, WORLD-387) |
| WORLD-075 | G6 | stays | - | zero in what rules §3.2 lists as zero for kind 7 and after `answer_ms` |
| WORLD-101 | G6 | stays | - | `records_advice` in the manifest |
| WORLD-111 | G6 | stays | - | W1 when the number of `ADVICE` records differs from the manifest |
| WORLD-123 | G6 | stays | - | W11 for an `ADVICE` with a wrong slot, account or issuer |
| WORLD-137 | G6 | stays | - | the kinds 54 to 64 in the table order of world §8.3 |
| WORLD-140 | G6 | stays | - | what the column "Touches" names for the kinds 54 to 64 |
| WORLD-149 | G6 | stays | - | `mutate` counts an `ADVICE` under its kind |
| WORLD-217 | G6 | stays | - | a manifest of 5 that names kind 54 is refused, one of 6 is read |
| WORLD-227 | G6 | stays | - | step 2 of world §8.1 for a base of version 6 |
| WORLD-232 | G6 | stays | O6 | with every kind of version 6 applied once, the model dead-letters with each reason 1 to 11 |
| WORLD-329 | J6a | stays | G6 | `card-year mutate` over a base of version 6 whose target has lost its stream |
| PROOF-007 | J6a | stays | G6 | `check-stream` prints the ids of the new properties (W21 on) for a stream of version 6 that breaks them |
| PROOF-216 | J6a | stays | O6, W6 | `compare` gives the model the four stand-in parameters of the manifest (`src/proof/predict.rs`, `oracle_params`). No line of version 6 says this but this one, and without it J6a cannot hand on "0 differences over `standin`" |
| PROOF-569 | J6a | stays | G6 | each of the ten stand-in settings as a flag (with PROOF-1318 to 1320) |
| PROOF-207 | O6 | stays | - | a stand-in parameter the rules do not accept is refused by name (with PROOF-1354) |
| PROOF-183 | C6 | stays | J6a | V18 between `--previous` and the checked image, both of version 6 |
| PROOF-184 | C6 | stays | J6a | V17 in the form of version 6 (code 6 counts beside 1) against the egress file |
| PROOF-185 | C6 | stays | J6a | V18 against the latest kept image of a run of version 6 |
| PROOF-186 | C6 | stays | J6a | `recon_breaks` and `ticks_ignored` at 6; the clause on flags ends at 5 and PROOF-1376 takes its place |
| PROOF-187 | C6 | stays | J6a | what a report of a violation names, for an image of version 6 |
| PROOF-188 | C6 | stays | J6a | VS3 to VS6 named as skipped when they cannot be evaluated (with PROOF-1346) |
| PROOF-189 | C6 | stays | J6a | `check` exits 1 for a violated invariant of version 6 |
| PROOF-190 | C6 | stays | J6a | `run --check-invariants` at 6 evaluates on the image read back |
| PROOF-191 | C6 | stays | J6a | the same on a restored image |
| PROOF-192 | C6 | stays | J6a | a run of version 6 goes on after a violation |
| PROOF-193 | C6 | stays | J6a | and exits 1, naming the first violating epoch |
| PROOF-545 | C6 | stays | J6a | `INV-029` evaluated on an image of version 6 |
| PROOF-559 | C6 | stays | J6a | the report of V17 at an approval, with an approval of `response` 6 |
| PROOF-702 | C6 | stays | J6a | the line `skipped` names VS3, which is evaluated at fewer epochs than are checked |
| PROOF-1013 | C6 | stays | J6a | V17 against a short egress file of a run of version 6 |
| PROOF-427 | C6 | open now | J6a | the output of a run of version 6 has the lines that proof §4 gives "from rules version 6 on" (`advices`, two more names on `responses`: PROOF-1321, PROOF-1323). From J6a to C6 a run of `standin` prints without them |
| RULES-INV-001 | J6b | stays | E6, C6 | V1 on the tables of version 6: an unadvised approval has no hold |
| RULES-INV-005 | J6b | stays | E6, C6 | evaluated on images of version 6 |
| RULES-INV-006 | J6b | stays | E6, C6 | evaluated on images of version 6 |
| RULES-INV-007 | J6b | stays | E6, C6 | evaluated on images of version 6 |
| RULES-INV-012 | J6b | stays | E6, C6 | evaluated on images of version 6 |
| RULES-INV-015 | J6b | stays | E6, C6 | evaluated at clean barriers of version 6 |
| RULES-INV-029 | J6b | stays | E6, C6 | evaluated on images of version 6 |
| PROOF-196 | S6 | stays | J6b | a kill run with `--check-invariants` over `standin-noon` counts VS1 to VS6 among what its lives evaluated |
| PROOF-274 | S6 | stays | - | nothing, unless a sweep gets a stream of version 6: proof §6 names none (searched for `standin` there) |
| PROOF-962 | S6 | stays | J6b | a case of the row `standin` of proof §11.4 without the TICKs that row requires fails the allocation test (with PROOF-1374) |

- **The checker's lines stay `[x]` between J6a and C6.** For that stretch proof-design §8 ("A rules version the checker does not follow") defines what the checker does at 6: it evaluates nothing, names everything as skipped with the version as the reason, and `check` and `run --check-invariants` exit 2. That is a refusal that says so, and C6 is the lane that makes the checker follow 6. `T6/REOPENED.md` recommends the other way (J6a opens, C6 closes). Cheaper to reverse: leaving them, since opening is one commit at any time.
- **`PROOF-427` is different:** from J6a on a run of version 6 prints its output without the lines of version 6, and nothing says so. Open it now, or give `PROOF-1321` and `PROOF-1323` to J6a.
- **`RULES-INV-018`** is in the author's list, but it says "where `R` is 3 or lower". It asks nothing at version 6. Its counterpart from 4 on is `RULES-LIFE-028`, in section 4.
- **Already opened as lines of the year change** and so not here: `ENGINE-RUN-137`, `ENGINE-RUN-222` (section 8).
- **The class is not closed.** The lists came from two searches (a cited section that grew; words like "each kind", "an invariant"). `PROOF-216` has neither: it says "the model's parameters", and there are four more of them now. A rule that does not depend on a search: a lane that changes, for version 6, a function whose `@spec` comment cites a version-less `[x]` line proves that line again at 6.

## 7. Decision D-1006: what closes for good and what is opened again

**Close at version 6 and stay closed (30):** RULES-LIFE-007, RULES-LIFE-009, RULES-LIFE-010, RULES-LIFE-017, RULES-LIFE-021, RULES-LIFE-023, RULES-LIFE-025, RULES-LIFE-026, RULES-LIFE-028, RULES-LIFE-030, ENGINE-OPS-021, RULES-WIRE-038, RULES-AUTH-042, RULES-AUTH-046, RULES-SETTLE-031, RULES-SETTLE-036, RULES-SETTLE-037, RULES-SETTLE-038, RULES-SETTLE-040, RULES-SETTLE-046, RULES-SETTLE-047, RULES-STMT-027, RULES-INV-009, WORLD-056, WORLD-060, WORLD-061, WORLD-062, WORLD-063, WORLD-386, PROOF-397. Each ends at 6 in its own words; `PROOF-397` names version 6 alone.

**Close at version 6 and are opened again when the text of version 7 is joined (390):** every other line of sections 3 to 5 (rules 161, engine 74, world 100, proof 55). All of them cover version 7: "N or higher", a list up to 21, or an end at 7 or later. `T6/classify.py`, run with 7 in the place of 6, finds them again; so does column "to" of sections 4 and 5. The new lines of version 6 that say "6 or higher" join them then.

A line of this kind that a lane cannot prove at 6 stays `[ ]` with its reason in the lane's `MARKS.txt`.

## 8. Open lines that are not version 6's

None of these stands in a lane of version 6, and the script checks that none is in sections 3 to 6.

- **Year change (5):** ENGINE-RUN-045, ENGINE-RUN-137, ENGINE-RUN-222, PROOF-174, PROOF-573. They wait for the landing "year change 5 to 6" of `P6.md` §2.3. `ENGINE-RUN-137` and `ENGINE-RUN-222` also lean on engine §5.4, which version 6 lengthened: E6's runs of version 6 under an ordinary manifest exercise them, but the marker is not E6's to ask for.
- **First claimed at a later version (10):** RULES-WIRE-016 (11), RULES-WIRE-083 (7), RULES-WIRE-084 (7), RULES-WIRE-085 (7), RULES-WIRE-115 (7), WORLD-010 (13), WORLD-011 (13), WORLD-068 (7), WORLD-301 (15), WORLD-390 (7).

## 9. What O6 and E6 read first, and what they do not build yet

### O6

1. `NOTES/out/v6/P6.md` §1.2, §1.3, §1.5 and the brief of O6; `NOTES/out/v6/RULINGS-V6.md`; sections 4 to 6 of this page.
2. `rules/stand-in-design.md`, whole. §2 (terms, the four parameters and their ranges), §3 (records: kind 7, `answer_ms`), §4 (slots and codes), §5 (intake), §6 (settlement), §7 (what stand-in means for versions 3, 4 and 5), §9 (invariants and the new forms of V8, V10, V11, V13, V16, V17, V28), §11, §12.
3. `rules/stand-in-specs.md`: "Who is bound", `STANDIN-001` to `091`, and both tables of counterparts at its end (the 23 lines that end at 5).
4. `rules/stand-in-examples.md`, S01 to S72.
5. `rules/rules-specs.md`: the paragraphs "Who is bound", "Words", "Notation", "Rules version 6". `rules/rules-design.md` where it names version 6: §1, §2.1, §3.2, §3.4, §4.1 to §4.4, §4.6, §5.2, §5.3, §6.3, §7, §9, §11.
6. `rules/approval-life-specs.md` and the LIMIT part of `rules/mid-year-rule-specs.md`, with their "Who is bound".
7. `proof/proof-design.md` §9.1, and the lines `PROOF-206`, `207`, `597`, `1065`, `1067`, `1205`, `1353` to `1355`, `1377`.
8. In the oracle: `oracle/src/plan.rs:47` (`1..=5`, the place that refuses 6) and lines 69 to 105 (the version thresholds); `oracle/src/settle.rs:561` to `567`; `oracle/tests/invariants.rs`, `approval_life_streams.rs` and `request_limit_streams.rs` for the invariant rows of section 4.

### E6, and W6 in it

1. `NOTES/out/v6/P6.md` §1.2, §1.3, §1.5 and the brief of E6; `RULINGS-V6.md`; sections 3 to 6 of this page.
2. `engine/engine-design.md`: §2, §3.1 to §3.5, §4.1 to §4.3, §5.1, §5.4, §5.7. Version 6 has no section of its own there; it is written into these (searched: §2, §3.2, §3.3, §4.1, §4.2, §4.3, §5.1 and §5.7 name it).
3. `engine/engine-specs.md`: `OPS-079` to `099`, `TICK-039` to `045`, `SETTLE-089` to `092`, `RUN-228` to `234`, and the 75 old lines of section 3.
4. `rules/stand-in-design.md` and `rules/stand-in-specs.md` as for O6; `rules/rules-design.md` §3.2, §3.4, §4.3, §4.6, §5.2, §5.3, §6.3.
5. **Silent at 6 in `src/wire`** (the plan names the second and the fourth):
   - `record.rs:60`: `5 if matches!(rules_version, 2..=5)`. At 6 a `PAYMENT` would be an unknown kind.
   - `record.rs:61`: `6 if rules_version == 5`.
   - `layout.rs:668` to `669`: `3..=5 => 2`, `_ => 0`. At 6 LEDGER and STATEMENT would get the layout of version 1.
   - `layout.rs:673`: `AUTH[(rules_version == 5) as usize]`.
6. **In `src/settle/settlement.rs:432`** the arm `_ => approval.set_state(state::DECLINED)` catches every response code it does not name. Code 6 must not fall into it.
7. **What E6 cannot do alone:** `src/run/inputs.rs:60` takes a version only when `Rules::of` knows it, `src/run/constants.rs:36` to `46` reads the parameters through `Rules`, and the tests of settlement build a `Manifest` from `WorldParams { rules, .. }`. All of that is `src/world/params.rs` and `manifest.rs`, which are G6's (section 10, item 1).

### Not to be built yet

The merged text holds versions 7 to 18, 20 and 21 and the year change. Version 6 builds none of it. Where an old or a new line of version 6 names it, the clause is an exception for later and cannot be proved now:

- **The list of versions.** Lines say "1, 2, … 18, 20 or 21". `RULES_VERSIONS` ends at 6; 7 and up are refused until each is built (`P6.md` §2.2).
- **The year change** (`rules/year-change-design.md`, engine §5.8, `SWITCH-054` and higher, `first.manifest`, the image `PROOF-1405` names). The clauses "of a changed year" in `STANDIN-051`, `070`, `072`, `073`, `078`, `ENGINE-TICK-041` to `043`, `045`, `PROOF-1341`, `1344`, `1345`. At version 6 `ENGINE-RUN-233` and `234` say all there is: a change into 6 or out of it is refused.
- **Version 7:** bits 3 to 5 of `APPROVAL.legs`, the kind `REVERSAL`, the state `REVERSED` (`PROOF-1194`), APPROVAL bytes 24 to 31 (`RULES-INV-013`), the forms of V8 and V11 for 7.
- **Version 8:** AUTH bytes 6 to 7 (`STANDIN-026`), `INTEREST-039` (`STANDIN-072`), the form of V13 for 8.
- **Version 9:** refund slots and the new `slot_count` (`WORLD-007`, `WORLD-100`, `RULES-WIRE-017`), `REFUND-054`.
- **Version 10:** bytes and a scratch byte for `card.edge` (`ENGINE-OPS-003`, `008`, `028` end at 9), forged requests (`PROOF-050`).
- **Version 12:** the wider masks (`ENGINE-OPS-004`, `005`, `025`, `026` end at 11).
- **Version 13:** which approvals a step visits (`ENGINE-SETTLE-070`, `076`, `087`, `ENGINE-TICK-033` end at 12), `LIFE-163` (`STANDIN-067`), `ENGINE-SETTLE-194`.
- **Version 15:** a `PAYMENT` addressed elsewhere (every "lower than 15"), `PAY-077` (`RULES-LIFE-020`).
- **Version 17:** an `ADVICE` that does not set bit 2 (`ENGINE-SETTLE-091`), AUTH bytes 46 to 47 (`ENGINE-TICK-037`), the limits over a block of days. `STANDIN-092` and higher are its lines; there is no free STANDIN number.
- **Version 18:** openings after the first TICK (`WORLD-028`, `029`, `120` end at 17).
- **Versions 20 and 21:** a network that does not always pass (`ENGINE-OPS-013` ends at 19), and what stands in front of the engine (`ENGINE-RUN-069`, `121`, `129`, `ENGINE-SETTLE-078`, `PROOF-050`, `083`, `088`, `435` end at 20).

For O6 the same list holds for the rules lines. `Model::from_table` (`PROOF-1377`) is for tests of version 6; it is not the start of a changed year.

## 10. What the plan must change

1. **E6 waits for a part of G6, and G6 waits for O6.** The run module takes the rules version and every version parameter from the world's `Rules` and `Manifest` (section 9, E6, item 7). With W6 alone `RunConstants::new` takes `R` = 6, but no `Manifest` can state the parameters of version 6, and `start` refuses the version. So `ENGINE-RUN-228` to `234`, every old `RUN` line, the resumed runs of `TICK` and `SETTLE` and the tests of settlement that build a manifest cannot be shown at 6 before `Rules::of(6)` and the manifest of version 6 exist. Proposed: the groups "Parameters and refusals" and "Manifest" of G6 (with `WORLD-465` to `476` and `497` to `506`) become its first commits, started beside W6 and handed over like W6. They need no oracle.
2. **Files of `src/proof` without an owner in §1.3:** `generate_cmd.rs`, `rundir.rs` (their lines are with J6a here), `check_cmd.rs` (C6), `schedule.rs`, `probe.rs`, `parent.rs`, `measure.rs` (S6), `export_cmd.rs`, `sim.rs`, `power.rs` (no line of version 6).
3. **J6a needs `src/proof/predict.rs`, which §1.3 gives to X6.** `oracle_params` must hand the four stand-in parameters to the model before a `compare` over `standin` can end with 0 differences (`PROOF-216`, section 6).
4. **`PROOF-427`:** open it now, or move `PROOF-1321` and `PROOF-1323` from C6 to J6a (section 6).
5. **The brief of T6 calls the list "work for J6a, C6 and X6".** By the lane that must write something: G6 106, E6 69 and evidence for 140 more, O6 5 and evidence for 170, W6 7 and evidence for 22, C6 41 and evidence for 23, J6a 9, S6 6, X6 4. The briefs of O6, E6 and G6 should name sections 3 and 4 of this page.
6. **`MARKS.txt` needs two more columns:** the program the row is about (oracle or pipeline), because two lanes hand over the same id, and whether the row is a version-less line proved again.
7. **The brief of W6 names two silent places; there are four, and one in settlement** (section 9).
8. **An edge line is proved by two lanes.** W6 shows that 99 is refused; that 6 is taken can be shown only after G6. J6a sets the marker with both.
9. **Version 7 starts with a reopening.** By D-1006 about 390 of these lines and the "6 or higher" lines among the 264 new ones are open again when its text is joined. The lane that does it needs `classify.py` and this page.

## 11. How this was made, and what was not verified

- `T6/reader/lbl/build.sh` (shell and `awk`) gives each of the 420 its lane by the rules of section 2 and writes this page from the files beside it: `info.tsv` is every line of the specs files at `a3964d8f` with its section and marker; `cites.tsv` is a `grep` of every `NC-GYM-CARD-…` id in `gym/card-year` at `2af7f04b` (the two commits after it changed no Rust file), by source area; `lines-by-lane.tsv` is the result, one row a line.
- `lines_by_lane_check.sh` (shell, `grep` and `awk`; a quarter of a second) shares no code and no table with `build.sh`. It reads this page, `T6/reopened.txt` and the specs files of `cc/v6` and of `e09a6038`, the commit version 5 was built at. It passes on this page and fails on each of ten copies broken in one place (an id dropped, an id in two lanes, a line of the year change placed, another marker lane, a row dropped, an open line given as "stays", "(to 6)" dropped, an id missing in section 8, a lane that is none, a two-program row without the oracle).
- I read every one of the 420 lines in a shortened form and the 47 of section 6 in full. The notes of sections 3, 5 and 6 are mine, not a script's.
- **"test" is an estimate.** I did not open the tests. Where I wrote "code" I saw the place in the source or the line names a list that must change; where I wrote "test" there may still be code to change.
- **The pipeline lane of a two-program line** (W6 or E6) follows where the line is cited today. A line cited in `src/wire` and in `src/ops` went to E6, but for `RULES-LIMIT-004` and `RULES-LIMIT-005`, which I gave to W6 by hand (the kind table).
- **Not checked:** that every old line is still true of the rules at version 6 as the text says ("every other line that holds at version 5 holds at version 6 as well"). A lane that finds one that is not reports it; `stand-in-specs.md` has the counterparts only for lines that end at 5.
- **Not searched:** further version-less lines of the kind of `PROOF-216`.
