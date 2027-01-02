# Corrections of lane P5d after its inspection: `cc/v5-change`

Work list: `INSPECT.md`. Scripts, plants and logs: `fixes/`. Base `78a4db83`, head `e3b990ee` (8 commits, not pushed). Scratch clones: `~/projects/cy-scratch/fixchange.QBJc/` (`run1`, `run2`, `run` at the head, `plant` with `fixes/plants.py`, `before` and `cost` for the times).

| | Commit | What | Shown by |
|---|---|---|---|
| Finding 1 | `80af158e`, `e3b990ee` | The tasks are counted until their number has stood for 15 readings 20 ms apart, 60 s at most. No clock is read: the source scan forbids one outside `measure.rs` | Plant LATE-STAGES (the engine starts each stage 60 ms late, in the clone alone): green. With COUNT-AT-ONCE, the count of `78a4db83`: red, `left: 3, right: 4`, the failure of the inspection. Soak at `e3b990ee`, whole program and the test alone: `fixes/soak-1.log`, `soak-2.log`. At `36c1c25b`, before the count lost its clock: 9 whole runs and 30 alone, 0 failures (`fixes/soak-at-36c1c25b.log`) |
| Finding 2 | `38601d39`, `36c1c25b` | `begun` in `src/proof/change.rs` makes T0 and takes the oracle's outputs; the suite and `complete` use it | ORACLE-IS-T0: red, no finding where SWITCH-013 is required. Its first run, against a test that still reused a run directory, was red too, for that and the planted reason |
| Finding 3 | `51f1e3f4` (test), `5ee83aae` (judge) | Every run and the oracle need the tables of exactly the stream's barriers; `a_table_that_is_not_there_is_missed_in_one_run_and_in_all_of_them` cites SWITCH-012 | Red before the check: `fixes/red-012.log`, only N1 to N5 named. MISSING-TABLE-IS-EQUAL and NO-TABLES-NEEDED: red |
| Finding 4 | `5b4d79b1` | Row N3 of Y14 | The lib tests `limit::` read the page; green in the leg |
| Cost | `c101e763` | `year.rs` takes Z from `world()` | `fixes/times.log`, machine alone, other agents compiling, in turn: 67.8 s before, 53.9 s with this change alone (`fixes/cost-only.diff`), 83.4 s the head with its four new tests; again 142.0, 131.0, 132.9 s. The same 29 tests before and after the change. The head's four new tests use up what it saves |
| Finding 5 | `36c1c25b` | Below | `fixes/plants-summary.txt` |

`a_limit_rule_that_is_wrong_in_every_run_is_found_by_the_oracle` cannot hold finding 2, as the inspection proposed: it writes wrong outputs over a comparison whose oracle outputs, taken from a right T0, are the right ones. So a test of its own gives the oracle another limit (4) than the lives read from their file (3), and requires SWITCH-013.

A failure by SWITCH-012 was counted by the assertion `must-differ-and-does` alone, which is not made of T0 to T3; it would have been a failed case without a text. It now counts by the first assertion made of the run.

## Finding 5, in the order of the page

Every plant below is red in the named test for the planted thing, and the test is green at the head.

| Clause | Test | Plant |
|---|---|---|
| The version from the rules applied (SWITCH-018, PROOF-1304) | `a_life_writes_down_what_it_applied…`: a manifest of version 4 and no flag | RULES-FROM-REQUEST (mine) |
| Line numbers of an incomplete result (SWITCH-036, PROOF-1306) | every incomplete case of `requires` | NO-LINE-NUMBERS |
| Digests and fields of lives in the report (SWITCH-042) | `the_suite_passes…`: T0's digests against the oracle, five lives against their files | REPORT-SWAPS-SINKS, REPORT-NO-RULES |
| The position reached (SWITCH-045) | `a_life_writes_down_its_phase…`: the whole text, equal | REACHED-ONE-MORE |
| The second look (SWITCH-046) | `a_record_that_is_changed_while_the_other_runs_are_made_fails_the_suite` | NEVER-LOOKS-AGAIN |
| Before it touches a file (PROOF-694) | `a_raw_life_has_no_record` | RAW-RECORD-TOUCHES |
| Invariants in T2 and T3 (PROOF-1308) | `a_changed_run_whose_first_part…`: each of the four kills and T3 | INVARIANTS-T1-ONLY |
| Made over an empty directory (SWITCH-047) | `a_run_over_a_directory_that_held_an_output_counts_as_not_made` | ALWAYS-FRESH |
| N4's dead letter (SWITCH-029) | `who_ran_which_version…`: true of N1 and N4 alone | LIMIT-DEAD-ALWAYS |
| T0's version, beginning and end (SWITCH-013) | `the_throughout_run_is_judged…`: five edits | T0-ONE-LIFE-ONLY |
| First, last and July barrier of a long stream (SWITCH-025) | `a_year_with_a_history…` | LONG-NEEDS-NO-FIRST, JULY-NOT-NEEDED (mine) |
| Where the kills fell (SWITCH-026) | `a_run_that_was_not_made…` | KILL-026-ANYWHERE |
| At least twice, at offered barriers (SWITCH-027) | the same | T3-ONCE |
| Offered (SWITCH-028) | `who_ran_which_version…` | STOP-NOT-OFFERED |
| Three arguments (SWITCH-029) | the same | ARGS-LOOSE |

Also red, and not run by the inspection: T0-RESTARTED, AFTER-KILL-EARLY (`the_complete_comparison…`).

**Left open**, all from section 1 of the page:
- SWITCH-018: that `rules` is also the version of the operators. The record takes it from the constants settlement was built with; the life has no second source. The new test shows only that it is not the command line.
- SWITCH-028, "together applied at least one record": a first part that begins at 0 and stops at a barrier has read its CHECKPOINT, so a run that breaks this alone does not exist.
- SWITCH-050, a change in July: without one SWITCH-025 is not met and no year is claimed, so `shows_a_year` cannot be seen looking at July by itself.
- PROOF-1306, exit codes 1 and 2 of a process: a right program gives neither for this suite. The tests hold the report that `attack_cmd.rs` turns into them.
- Y17, rows 10 and 17 are not tied to the words of the page.

In MISSING-TABLE-IS-EQUAL's place nothing wrong passes any more, since SWITCH-012 fails as well; the test asks for SWITCH-013 or SWITCH-040 beside it.

## The runs that count, at `e3b990ee`

Each with the head, a clean tree and `back 0` before and after (`fixes/turn.txt`), after `cargo clean`:
- Leg: 3,684 passed, 0 failed, 19 ignored, 878 s (`fixes/leg.log`). Against the leg of `78a4db83`: no name gone, 4 new, no other result. Release `settle`: 208 passed.
- It is the second leg. The first, at `36c1c25b`, had one failure: the source scan found `Instant` in `tests/proof-change.rs` (`fixes/leg-at-36c1c25b.log`).
- Suite at `fast`: passed, 113 cases, 26.4 s; at `release`: passed, 127 cases, the claim is shown for a year, 71.1 s. Every planned kill landed.

Not run: the suite at `long`, `attack all`, the gate, the mutants.

## For the closing

- **Finding 6, the judge looser than three lines.** Smallest corrections, in `judge.rs`: (F3, SWITCH-026) in `is_cut`, for the kill in the restore, require that the life is the first of the run with version 5. (F19, SWITCH-028) in `changed_at`, require `stop.committed == Some(e)`. (F45) for every life that was not killed, require `records` to be the position after its stop, or the end of the stream, less `first`; no line says that this fails a comparison, so SWITCH-046 needs the clause first.
- **Finding 8, a life that finds its stop reached.** It leaves no record (no file, as far as the test can tell), and `a_life_writes_down_what_it_applied…` pins that. Smallest correction: a sentence in PROOF-1304 and in the table of `proof-design.md` §9.7, that such a life applies nothing and writes none, so a comparison that has one fails by SWITCH-046. No change of the program.
- `proof-design.md` §9.7, table of the runs, row N3 still says "with an image of zero slots in place of the committed one". It lacks "but for the run tag", as finding 4's row did. Not in this lane's files now.
- The position reached after a kill right after a commit is one behind the barrier's: the first call after the commit, the pull of the next record, is performed before the life dies (`probe.rs`, `die_if_planned`). That fits the definition of *position reached*. The design's "the first call after the commit has closed" does not say that the record is read.

No break of the program or the engine was found.
