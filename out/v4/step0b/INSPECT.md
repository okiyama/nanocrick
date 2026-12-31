# Inspection of step 0b: `cc/v4-v3c` at `7e39528e`

**Verdict: MERGE.** No blocking finding.

## Blocking findings

None.

## Non-blocking findings

1. **`proof-design.md` §13.2 (line 1745) says something false, in the row that this merge edited by hand.** It says that "`Settlement` allocates no heap memory while it looks for holds at their end" is "Not attacked". `a_step_that_ends_holds_or_posts_a_clearing_after_the_end_allocates_nothing` in `tests/alloc.rs` attacks it at version 4, and ENGINE-TICK-013 is `[x]`. The error is older than the merge; step 0's account names it. The page's own rule is that a row leaves the table with the change that adds its attack. Smallest change: delete the row.
2. **Version 3's own plant for the late-fee range (`E037`) no longer turns the test red.** `E037` removes the range from the manifest reader. Since `7401018c` `check_inputs` also derives the run constants, and that second check refuses the same manifest with the same code. The behaviour stays right, so this is no gap in RUN-037. With the range gone in both places the test is red at version 3 and at version 4, also when only the repeat amount is let through. The author's plant edited both places but his account does not say that version 3's alone passes.
3. **"I found no evidence there" is not right for 7 of the 14 INV lines kept open.** `every_barrier_of_pseudo_random_years_at_version_4_holds_v19_to_v25` in `oracle/tests/invariants.rs` cites INV-030 to 034, 036 and 037 and holds the oracle's table to them at version 4. It turned red when I made the oracle charge one cent more at version 4 alone. What is missing is evidence through the pipeline's checker, which evaluates nothing at version 4. Leaving them open is the careful reading, but L4a should know that the test exists.
4. **WIRE-143 has part of its evidence at version 4.** With another default for the first fee at version 4 alone, two tests of `tests/world-params` fail. The part about the manifest that a command writes has none, so open is right.
5. **The rule is not applied to lines that were `[x]` before.** INV-001, 005 to 010, 012 and 014 to 017 also speak of "any stream" and stay `[x]`, while the checker evaluates none of them at version 4. That was so at `5b469583`; this merge did not touch them. I did not look for other evidence at version 4. L4a should cover them with the 14.

## 1. The merge

By script over `5b469583`, `84593f62`, their base `e1e45c60` and the result.

| Check | Result |
|---|---|
| Requirement lines | 2,225, as on `cc/v4`; none lost, twice or new. 41 markers go from `[ ]` to `[x]`, none the other way. Three texts change (PROOF-757, 956, 958), all to version 3's |
| Open lines | 147 before, 106 after: proof 83, rules 19, approval-life 4 |
| Test functions (by file and name) | base 2,781, `cc/v4` 2,945, version 3 2,786, result 2,949. Lost from `cc/v4`: two, both renamed by version 3. Lost from version 3 and not in the base: three, as the author says. One name is on neither side, the renamed fee range test |
| `BREAKS.md`, `src/`, `oracle/` | Equal to `5b469583` |
| `RESULTS.md` | Equal to `84593f62`; `cc/v4` had not changed it |
| `src/proof/errors*`, `tests/proof-errors*` | Equal to `84593f62` |
| `crates/`, `conformance/` | No difference from either parent |

**The seven conflicts**, read in the combined diff. The two specs files take version 4's wider text and the marker by the rule. In `proof-design.md` the row about late fees and allocation is gone, rightly, because §11.4 now has late fee streams; the other row is finding 1. In the README, the sentence on the attack suites gave way to version 3's link, and the item for version 4 is whole. `inputs/tests.rs` is version 4's file. `run-assemble.rs` runs every pair of the four versions, both ways. `run-start.rs` has version 3's two new tests.

**The README's sentence on the recorded rows** is true. `crates/` does not differ between `78397d16`, `2381b558` and here, while `src/settle` and the oracle do differ from `78397d16`.

## 2. The markers

**The 41.** Only RUN-037 has a premise that reaches a parameter of version 4. It has tests there for the fees and for the term of a hold, and both turned red. RUN-113 is about a function that knows no version. INV-038 is bound to `R` 1 or 2, and STMT-075, 101, 106, 107 and 108 to `R = 3`. The 33 PROOF lines are about `attack errors`, whose streams have versions 1 and 2, and about `BREAKS.md`. I read 16 of the 41 with their tests (those in the plant table) and found none that should be open.

**The 19.** STMT-063, 064 and 103 truly lack evidence: with the whole late fee part of the statement line left out at version 4 alone, all 255 tests of `proof-core` pass. INV-019, 020 and 021 are about a checker, which evaluates nothing at version 4. INV-036 and WIRE-143 are findings 3 and 4. I found no line that must change sides.

## 3 and 4. The inspector's plants

One hold of the machine lock on 31 December, 14:21:38 to 14:26:09. The load was 4.5 at the start and 6.7 at the end, with 18 suspend lines before and after. Each test was green without the plant directly after its run with it. 18 plants over 16 of the 41 lines, all red.

| Line | Plant, and how it differs from the author's 14 | Test program | Red |
|---|---|---|---|
| RUN-037 | No fee range at version 3 in either place (his: version 4, or a limit one cent low) | run-start | 1 |
| RUN-037 | No fee range at version 4 in either place (as his; for question 4) | run-start | 1 |
| RUN-037 | No range for the repeat amount alone at version 4 (his: both amounts) | run-start | 1 |
| RUN-037 | A term of 3,661 days is accepted (his: none on the term) | run-start | 1 |
| RUN-113 | Beside an invalid image a sink that stands is cut (his: a dangling link) | run-start | 2 |
| INV-038 | A fee byte in a version 2 statement is not reserved (his: V24 and V25 evaluated) | proof-check | 2 |
| STMT-106 | The possible fee is the repeat amount (his: none on this line) | proof-core | 2 |
| STMT-108 | The possible fee is the first amount (his: none) | proof-core | 3 |
| STMT-107 | With both amounts 0 the possible fee is 1 cent (his: none) | proof-core | 2 |
| STMT-075, 101 | The year is that of the due day (his: the total not added up) | proof-core | 1 |
| PROOF-942 | Any exit code counts as a report of the error (he planted nothing on PROOF lines) | proof-errors | 1 |
| PROOF-944 | The first call after the failed one is not looked at | proof-errors | 1 |
| PROOF-941 | The partition goes by `n mod 3` | proof-errors | 3 |
| PROOF-1117 | The storage goes on by `n` alone | proof-errors | 3 |
| PROOF-1113 | A hostile stream without dead letters passes | proof-errors | 1 |
| PROOF-1114 | A restarted run without a tail passes | proof-errors | 1 |
| PROOF-1161 | Four commits are enough | proof-errors | 1 |
| PROOF-407 | B-072 is no longer of the class `engine` | proof-errors | 1 |

Version 3's own plant and the probes of the open lines:

| What | Result |
|---|---|
| RUN-037, version 3's plant `E037` alone | **Not red** (finding 2) |
| INV-036: the oracle charges one cent more at version 4 alone | Red, 1 (finding 3) |
| WIRE-143: another default for the first fee at version 4 alone | Red, 2 (finding 4) |
| STMT-063, 064, 103: no late fee in a statement line at version 4 alone | Not red, 255 passed: rightly open |

## 5. The two small commits

- `e96e7454` adds one citation. The named test turned red under all three plants on the possible late fee, so it does catch the line. STMT-103 stays open for version 4.
- `7e39528e` adds the paragraph to `rules-design.md` §6.4 and the words to the README. They agree with each other and with the text form, which has two totals, no heading "Fees" and no list.

## The author's run

`leg.log` adds up to 3,083 passed, 0 failed, 18 ignored. `turn.txt` shows a clean tree at `7e39528e` and no suspend.

## Not verified

- The whole leg and the release settlement test were not repeated; the counts are read from the logs.
- 25 of the 41 closed lines have no plant of mine here; for the PROOF lines among them the evidence is version 3's.
- 14 of the 19 open lines have no plant of mine; I judged them by the tests that cite them.
- The wording of 12 CFR 1026.7(b)(6)(iii): no network was used.
- The digests and counts in `RESULTS.md`, and the attack suites and `attack mutants` as commands.
- The 18 ignored tests and the other legs of the gate.
