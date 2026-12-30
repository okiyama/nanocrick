# Backlog from the working notes

Swept on 30 December 2026, around 13:00. Other lanes were still writing then, so a later page may close an item.
Facts are copied from the pages. Nothing was built or run. Branches were read with `git` where a page alone did not settle a state. No judgement is made on whether an item matters.
Paths are under `out/` unless they start with another folder.

**States.** *Done later*: a later page or branch shows it closed. *In the plan*: `vfinal/PLAN.md` or `vfinal/NEVER.md` names it, or a task or rulings page gives it to a lane still to come, or the register keeps it for the owner's review. *OPEN AND UNOWNED*: none of these.

**Words.** A *lane* is one agent's work branch. A *break* is a numbered known fault in `BREAKS.md`. A *plant* is an error put in on purpose to see a test fail. `[x]` and `[ ]` mark a requirement line as met or not. The *register* is `DECISIONS-FOR-REVIEW.md`. The *oracle* is a second program that works out the right answer. The *checker* is `card-year check`. A *suite* is a group of attack tests. A *leg* is one command of the *gate*, the test commands in `AGENTS.md`.

## Counts

255 items.

| Kind | done later | in the plan | OPEN AND UNOWNED | all |
|---|---|---|---|---|
| test gap | 10 | 36 | 49 | 95 |
| text | 14 | 33 | 23 | 70 |
| decision waiting on the owner | 3 | 28 | 10 | 41 |
| source not read | 0 | 4 | 10 | 14 |
| machine | 4 | 4 | 9 | 17 |
| tidy-up | 4 | 5 | 9 | 18 |
| **all** | 35 | 110 | 110 | 255 |

| Version or lane | done later | in the plan | OPEN AND UNOWNED |
|---|---|---|---|
| Versions 1 and 2, engine and tools | 19 | 4 | 79 |
| 3 | 5 | 15 | 9 |
| 4 | 6 | 18 | 8 |
| 5 | 2 | 21 | 5 |
| 6 | 0 | 8 | 3 |
| 7 | 1 | 6 | 1 |
| 8 | 0 | 4 | 0 |
| 9 | 1 | 6 | 2 |
| 10 | 0 | 4 | 1 |
| 11 | 0 | 2 | 1 |
| 12 | 0 | 2 | 1 |
| 13 | 0 | 4 | 0 |
| 14 | 0 | 1 | 0 |
| 15 | 0 | 1 | 0 |
| 16 | 0 | 2 | 0 |
| 17 | 0 | 6 | 0 |
| 18 | 0 | 1 | 0 |
| 19 | 0 | 1 | 0 |
| Wire edge (no version) | 1 | 4 | 0 |

## OPEN AND UNOWNED, by version

The number is the item in the full list. Versions not shown have none.

### Versions 1 and 2: engine, test tools, sources, older work (79)

- 2 (test gap). Break B-072 (a break is a numbered known fault in `BREAKS.md`) stays open in one of its three ways: a failed directory sync.
- 3 (test gap). Break B-003: damage to committed output or dead letters is not noticed at resume.
- 4 (test gap). Break B-013: a program that swaps the stream or images while `start` checks them gets past the checks.
- 5 (test gap). Break B-019: the oracle (the second program that works out the right answer) names the wrong settings when it refuses a table as too large.
- 6 (test gap). Break B-021: `start` without expected values passes a run whose output files are one file, or whose offset was forged.
- 7 (test gap). Break B-033: the kill suite passes with a wrong prediction for a kill at the rename that installs a savepoint.
- 8 (test gap). Break B-047: a tick handler makes the next commit rewrite the whole table, and no engine test pins that rule.
- 9 (test gap). Break B-088: safe Rust can reach undefined behaviour through the engine's state table.
- 10 (test gap). Break B-090: `attack sim` fails on a loaded machine.
- 11 (test gap). Break B-095: after a `--fresh` whose directory sync failed, a power cut can bring back an old savepoint beside new, short output files.
- 12 (test gap). Break B-099: a kill run made in `killed/` stops every later kill run of the directory around it.
- 13 (test gap). Break B-100: a kill run with an unreadable time variable exits 64 after it has written the stream.
- 15 (test gap). Break B-102: an `export` that was killed inside `killed/` stops every later kill run of the directory around it.
- 18 (test gap). The test of the known break B-095 asks only for one losing cut, so a repair of one image alone leaves it green.
- 19 (test gap). One test cites PROOF-430 but its cuts do not guard that line.
- 20 (text). No requirement line says what a run after a failed `--fresh` should survive.
- 23 (text). The design sentence says every later commit of a run is in place, but after a migrating restore the second is a creation too.
- 24 (text). Requirement lines PROOF-1118, 1119, 1154, 1160 and 1161 were left `[ ]` for the lane that closes their section.
- 26 (test gap). The kill suite at scale `long` keeps floors (minimum counts) computed from the older engine.
- 27 (test gap). A test still cannot tell the predicted survivor of a torn header from the predictor's own formula.
- 29 (machine). The repair of the savepoint loss was never tried with a real power cut or a failed sync on any device.
- 30 (machine). `cargo miri` was never run on the engine change.
- 32 (source not read). Nobody knows whether `murmuration` or `quantum-bio` read the removed field `CommitStats::truncated`.
- 33 (source not read). Nobody knows whether any version of the engine is on crates.io.
- 34 (test gap). Cases of torn 4 KiB pages with lost writes, partial sync subsets, and names of output files after a power cut are not covered.
- 35 (tidy-up). Two engine proposals were never inspected (`prop-restore`, `prop-sinks`), and `prop-tickdirty` is an untested snapshot.
- 36 (tidy-up). Four work lines of the first morning were never worked on (kills-v2, barriers-v2, attacks-v2, sim-v2).
- 37 (tidy-up). Six red teams were stopped with no report; their tools and logs are in `out/rt-*`.
- 40 (machine). The year was compared with the oracle for one seed only; seeds 9001 and 9002 were not rerun.
- 41 (test gap). A test (`without_a_world_flag_generate_and_run_make_the_default_world`) failed once under load.
- 42 (decision waiting on the owner). Test tooling decision: links inside a run directory protect what they lead to at any depth, a link back to a holding directory refuses every `--out` there, and unrelated run directories are not searched.
- 43 (decision waiting on the owner). Test tooling decisions of the fix-files lane: length compared before every push, `run` refuses beside a leftover file, lines marked `[x]`.
- 44 (decision waiting on the owner). Test tooling decisions of the fix-life lane: which older evidence a refused case brings back, and `attack power --case` may lose its new scratch.
- 45 (decision waiting on the owner). Test tooling decisions of the oracle-year lane: what a case reports when a run ends with an error, and a renamed design row.
- 47 (test gap). Five test gaps of the fix-life lane: the default wait, the lock order of `attack --record`, the quiet limit at release and long, the barrier lives' time, and a guard in `sim`.
- 48 (test gap). In `one_suite`, an error while old scratch is tidied away drops the report of a replay that ended.
- 49 (test gap). Three `proof-sim` tests of the power suite were not finished by the inspector.
- 50 (test gap). A false refusal (`CARD-E-FOREIGN-FILE`) follows a `compare` killed inside a kill run.
- 51 (tidy-up). `shorten.sh` with its default plan shows nothing.
- 52 (text). The design states one open window: a file cut between the length check and the write, or bytes changed without a change of length.
- 53 (machine). The cost of looking at a file's length for each push was never measured.
- 54 (test gap). The error-case test of the year holds only the words "epochs compared", not that no epoch is stated.
- 55 (text). Proof design 9.2 says more than the code does about which error a case reports.
- 56 (test gap). No test holds that `rerun.sh` stops when its directory cannot be removed.
- 57 (test gap). No test notices if the removal follows a link.
- 58 (machine). Not checked for the mutants repair: cargo 1.100, a real clock step (break B-096), B-017, B-051, a suite killed with SIGKILL, two `rerun.sh` at once.
- 60 (text). The export design still says each directory is listed once, though a run directory can be listed again.
- 61 (text). The first test of the export promise is broad: any directory mounted twice on the way ends it.
- 63 (test gap). Some export lines and plants were never shown able to fail by an inspector, and `export` on a file system that ignores case is not refused by name.
- 64 (test gap). The links-inside-directories code had no inspection at the time of the report.
- 65 (machine). The export mount test needs `unshare` and user namespaces. It was never run on the WSL2 machine, and the design does not say the gate needs them.
- 66 (test gap). Three items for a break entry after landing the export fix: the order of refusals 1156 and 1005, a silent 742, and standard output at step 1.
- 67 (test gap). Refusals for want of memory and `images/` that cannot be listed were never tried as a pair.
- 69 (test gap). Plant RUN-175 does not turn its test red; a sister test holds the line. The `proof-sim` file list is short.
- 70 (test gap). The merged card year tree of 25 December had no inspection as a whole.
- 71 (machine). The reference machine owes the measurements (`rerun.sh`), the rest of the long tier, the full packaging dry run and the long `nanocrick-dst` property suite.
- 72 (text). `BREAKS.md`, "Surviving mutants", still cites the run at `8bbba11`.
- 73 (tidy-up). Laptop changes to undo: a `rustup` component added by mistake, and scratch worktrees that can go.
- 76 (source not read). Sources behind the pages were not opened: ISO, Mastercard by script, the EMVCo and W3C specifications, Appendix M1, 90 FR 57890, 91 FR 80837, comments 52(b)(1)(ii)-1 and -2, 52(b)(2), 7(b)(6), 1026.6 and 1026.9, state law.
- 77 (source not read). Nobody searched for an official text published since the vacatur that states the late fee amounts in force.
- 79 (decision waiting on the owner). Decide how to handle dirty marking after a tick or the block directory before work on growth, and say in `RESULTS.md` how much of the time is the commit.
- 80 (text). Say in the design (HLD section 5) that the card year proves the handler path and ordering, and leaves ownership to the conformance matrix, or say where a second writer comes.
- 81 (text). Narrow the HLD goal and P7 to what was shown.
- 86 (decision waiting on the owner). Decide whether a silent decline at the seventeenth request in an hour is acceptable, and whether claim C4 should read "partial".
- 87 (text). Claims that are intended and not met in proof design 13.2 have no `[ ]` or `[D]` requirement line.
- 88 (decision waiting on the owner). Decide on an `AGENTS.md` rule for editing `oracle/`, and on a third reading of the rules.
- 89 (decision waiting on the owner). No document says who the adversary is.
- 90 (decision waiting on the owner). Decide whether a forward jump in request numbers may end an account for the run.
- 92 (test gap). The settlement index is not checked in release builds.
- 93 (text). The sentence "no verdict depends on speed" in the design is false.
- 94 (text). HLD section 9 row 3 says the fast tier attacks every claim at reduced scale; it does not.
- 95 (text). Requirement WIRE-121 allows two outcomes for one input.
- 96 (text). Requirement WIRE-008 says "shall accept" for a range the pipeline partly refuses.
- 97 (text). Two permissions let a conforming checker or program do less than meant.
- 98 (text). The proof design cites code line numbers and call order.
- 99 (text). Some design pages are too large to read in one pass.
- 100 (text). `BREAKS.md` names reviewers as people.
- 101 (text). Claim ids R4, R6 and R12 to R14 appear only in a table.
- 102 (text). Design pages hold process notes and history sentences.

### Version 3: late fee and overtaken payments (9)

- 116 (test gap). Stated values are complete for today's text only: a new sentence or a removed value goes unnoticed (PROOF-1070).
- 117 (tidy-up). An inspector's model script (`stated.py`) lacks case T13 and exits 1 on the text as it stands.
- 120 (test gap). PROOF-1179 is defended only by its author's plant.
- 121 (tidy-up). The whole leg passes in a git clone but a plain `git archive` copy fails 4 tests.
- 122 (test gap). The oracle suite holds report totals in 7 cases and lines in 3; all other report lines, with all 17 overtaken cases, are unheld.
- 123 (test gap). The plants of the join ran against six test targets only, not matrix, kill, errors, barriers, sim, world, ops, settle or the oracle package.
- 124 (test gap). The suites `sim`, `power`, `barriers`, `engine` and `external` run no version 3 stream.
- 125 (test gap). Rules lines cited by no oracle test (among them WIRE-013, 143, STMT-063, 064, 075, 101 and INV lines).
- 130 (source not read). Two agency notices on late fee thresholds stay out of the source list until someone opens them.

### Version 4: expiry of a hold (8)

- 135 (text). `world-design.md` 8.3 cites step 4 of 8.1 for a refusal that is step 5.
- 136 (text). Step 4 of engine design 5.4 does not list the run constants, so PROOF-429 holds only by the code.
- 137 (test gap). A flush of standard error in `end_holds` turns no test red.
- 139 (test gap). The independent Python model at version 4 needs `HOLD_DAYS` before its comparison runner works.
- 155 (test gap). No rule rejects an unknown state or an unused flag bit.
- 156 (test gap). The join did not trace the checker violations one by one, and one plant on the term value cannot be noticed.
- 157 (test gap). The version 4 text has 45 proof lines with no second reader, and two models with one source.
- 158 (machine). No attack suite over version 4 is run as a command except `oracle` and `invariants`, and the 17 ignored tests were never run by the version 4 lanes.

### Version 5: request limit and the change in mid-year (5)

- 174 (test gap). Two plants (I45, I46) in `src/world/check.rs` survive; they were left to the world lane.
- 181 (test gap). `CARD` scratch byte, OPS-061 and OPS-064 are silent in the pipeline notes.
- 183 (test gap). The test at line 282 runs at version 2 only, plant 52 cannot be noticed, the mutation pin was not made by Python, and the 17 ignored tests were not run.
- 187 (tidy-up). `cargo fmt --check` and `cargo clippy` are not legs of the gate and the base fails both.
- 191 (test gap). The old mid-year and other provisional-text inspections were not traced point by point to the rebuilt texts.

### Version 6: stand-in (3)

- 200 (source not read). The second network's stand-in rules were read from a summary, not as text.
- 201 (source not read). The message timer table of the network is not in the public manual.
- 202 (machine). The proof and error test runs for versions 6 and 7 were queued, then withdrawn, and not run.

### Version 7: reversal and clearing in parts (1)

- 208 (tidy-up). `src/run/inputs.rs:55` prints a range of versions that breaks if there is a gap.

### Version 9: merchant refunds (2)

- 220 (source not read). Not checked: the chargeback guide, other networks, rules 2.1, 2.2 and 3.8.4, state law, TILA, pending amendments, final texts of versions 6 to 8.
- 221 (decision waiting on the owner). Returned payments do not exist in the rules (silence 13).

### Version 10: front of the path (1)

- 227 (source not read). EMV Books and 3-D Secure were not opened (click-through; the owner would download them).

### Version 11: disputes (1)

- 231 (test gap). The disputes draft had no second blind reader.

### Version 12: tokens and virtual cards (1)

- 233 (source not read). The EMVCo tokenisation framework was not opened.

## All items

### Versions 1 and 2: engine, test tools, sources, older work

1. The ruling on the lost savepoint after a failed directory sync (break B-072) was given on a smaller loss. The larger loss was put to the owner again. No answer is recorded.
    - decision waiting on the owner; 1-2 / engine and tools; in the plan. Register, kept for the owner.
    - Source: `DECISIONS-FOR-REVIEW.md`, "Open, with no decision yet" 1 (30 Dec); `rulings/RULINGS-LIST.md` 1.2.
2. Break B-072 (a break is a numbered known fault in `BREAKS.md`) stays open in one of its three ways: a failed directory sync.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Accepted as a limit (D-191), with item 1 unanswered. No lane owns a repair.
    - Source: `BREAKS.md` on `cc/card-year`, B-072; `b072-followup/INSPECT-2.md` (29 Dec).
3. Break B-003: damage to committed output or dead letters is not noticed at resume.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open.
    - Source: `BREAKS.md` on `cc/card-year`; `cold-reader/REPORT.md` item 3 (25 Dec).
4. Break B-013: a program that swaps the stream or images while `start` checks them gets past the checks.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open. The entry says it is not defended.
    - Source: `BREAKS.md` on `cc/card-year`.
5. Break B-019: the oracle (the second program that works out the right answer) names the wrong settings when it refuses a table as too large.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open.
    - Source: `BREAKS.md` on `cc/card-year`.
6. Break B-021: `start` without expected values passes a run whose output files are one file, or whose offset was forged.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open.
    - Source: `BREAKS.md` on `cc/card-year`.
7. Break B-033: the kill suite passes with a wrong prediction for a kill at the rename that installs a savepoint.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open. Stated in proof design 5.5.
    - Source: `BREAKS.md` on `cc/card-year`.
8. Break B-047: a tick handler makes the next commit rewrite the whole table, and no engine test pins that rule.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open.
    - Source: `BREAKS.md` on `cc/card-year`.
9. Break B-088: safe Rust can reach undefined behaviour through the engine's state table.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open. The entry names a proposed decision page on `cc/m-prop-sound-table`.
    - Source: `BREAKS.md` on `cc/card-year`; `readme-truth/PLAN.md` "Breaks that are not simply fixed" (25 Dec).
10. Break B-090: `attack sim` fails on a loaded machine.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open. B-086 of the same kind is fixed (`HANDOVER.md`, fix-life).
    - Source: `BREAKS.md` on `cc/card-year`; `cold-reader/REPORT.md` item 15.
11. Break B-095: after a `--fresh` whose directory sync failed, a power cut can bring back an old savepoint beside new, short output files.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open, "Fix: none yet".
    - Source: `BREAKS.md` on `cc/card-year`; `HANDOVER.md` (25 Dec).
12. Break B-099: a kill run made in `killed/` stops every later kill run of the directory around it.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open.
    - Source: `card-year-next/INSPECT-MERGE-RUNS.md`; `BREAKS.md` on `cc/card-year`.
13. Break B-100: a kill run with an unreadable time variable exits 64 after it has written the stream.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open.
    - Source: `card-year-next/INSPECT-MERGE-RUNS.md`; `BREAKS.md` on `cc/card-year`.
14. Break B-101: `attack errors` could build its pipeline without `assemble` and no test would notice.
    - test gap; 1-2 / engine and tools; in the plan. Fixed on `cc/v3-attacks` (`8bc45d92`), not yet on `cc/card-year`. The lane is under inspection.
    - Source: `card-year-next/INSPECT-MERGE-RUNS.md`; `v3/L5/FOR-INSPECTOR.md` "Breaks".
15. Break B-102: an `export` that was killed inside `killed/` stops every later kill run of the directory around it.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Status open.
    - Source: `BREAKS.md` on `cc/card-year`.
16. The other breaks that `readme-truth` listed as open (B-075, B-076, B-085, B-089) are no longer open.
    - text; 1-2 / engine and tools; done later. `BREAKS.md` on `cc/card-year` no longer shows them as open.
    - Source: `readme-truth/PLAN.md` "Breaks that are not simply fixed" (25 Dec).
17. 34 requirement lines of the lane on input and output errors were still `[ ]` (not met).
    - test gap; 1-2 / engine and tools; in the plan. Partly done (RUN-193 and 194 are `[x]`). The `attack errors` lines are in item for version 3 closing (L6).
    - Source: `HANDOVER.md`, "The integrated branch" (25 Dec).
18. The test of the known break B-095 asks only for one losing cut, so a repair of one image alone leaves it green.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. The `BREAKS.md` entry now says so. The test is unchanged.
    - Source: `io-errors/INSPECT.md`, findings 3.
19. One test cites PROOF-430 but its cuts do not guard that line.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `io-errors/INSPECT.md`, finding 4.
20. No requirement line says what a run after a failed `--fresh` should survive.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `io-errors/INSPECT.md`, finding 6.
21. The known break was wider than its text: two more ways led to the same loss.
    - text; 1-2 / engine and tools; done later. The B-095 entry now names both ways.
    - Source: `io-errors/INSPECT.md`, findings 1 and 2.
22. The loss of the lost savepoint can outlive the run, and the texts did not say so.
    - text; 1-2 / engine and tools; done later. The proof design and `BREAKS.md` on `cc/card-year` now have the clause.
    - Source: `b072-followup/INSPECT-2.md`, "For later" (29 Dec).
23. The design sentence says every later commit of a run is in place, but after a migrating restore the second is a creation too.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page. The inspector says the text errs on the safe side.
    - Source: `b072-followup/INSPECT-2.md`, "For later" (29 Dec).
24. Requirement lines PROOF-1118, 1119, 1154, 1160 and 1161 were left `[ ]` for the lane that closes their section.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. 1118, 1119, 1160 still `[ ]` on `cc/card-year`. The version 3 closing lane lists 1110 to 1119, 1160 and 1161 (see version 3).
    - Source: `b072-followup/INSPECT-2.md` 4 (29 Dec).
25. Result rows for kills, barriers, sim, power and errors were due for the new engine.
    - machine; 1-2 / engine and tools; done later. `results-29-dec/RUNS.md` recorded 22 rows, fast and release.
    - Source: `b072-followup/NOTES.md`, "Left for others" (29 Dec).
26. The kill suite at scale `long` keeps floors (minimum counts) computed from the older engine.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `b072-followup/NOTES.md`, "Left for others".
27. A test still cannot tell the predicted survivor of a torn header from the predictor's own formula.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `first-commit/INSPECT.md`, non-blocking 6 (28 Dec).
28. Five design and readme points of the savepoint repair were still loose (design line, file systems named, btrfs, mount options, migrating restore in the power-cut test).
    - text; 1-2 / engine and tools; done later. Commit `d3ca5790` on `main` and the current state design.
    - Source: `first-commit/INSPECT.md`, non-blocking 1 to 5 (28 Dec).
29. The repair of the savepoint loss was never tried with a real power cut or a failed sync on any device.
    - machine; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later run.
    - Source: `first-commit/FOR-INSPECTOR.md`, "Not verified by anyone"; `prop-first-commit/REPORT.md`.
30. `cargo miri` was never run on the engine change.
    - machine; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later run. The GnuCOBOL part is done (item next).
    - Source: `first-commit/FOR-INSPECTOR.md`, "Not verified by anyone".
31. The GnuCOBOL side of the layout check had not run.
    - machine; 1-2 / engine and tools; done later. `gate-29-dec/tools-check/README.md`: legs 5, 8 and 9 ran with cobc 3.1.2.
    - Source: `first-commit/FOR-INSPECTOR.md`.
32. Nobody knows whether `murmuration` or `quantum-bio` read the removed field `CommitStats::truncated`.
    - source not read; 1-2 / engine and tools; **OPEN AND UNOWNED**. Not on this machine. No later page.
    - Source: `first-commit/FOR-INSPECTOR.md`; `rulings/RULINGS-LIST.md` "What nobody verified".
33. Nobody knows whether any version of the engine is on crates.io.
    - source not read; 1-2 / engine and tools; **OPEN AND UNOWNED**. The changelog says unreleased. No later page.
    - Source: `rulings/RULINGS-LIST.md` "What nobody verified" (28 Dec).
34. Cases of torn 4 KiB pages with lost writes, partial sync subsets, and names of output files after a power cut are not covered.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `prop-first-commit/INSPECT.md`, `REPORT.md`; `io-errors/INSPECT.md` "Not checked".
35. Two engine proposals were never inspected (`prop-restore`, `prop-sinks`), and `prop-tickdirty` is an untested snapshot.
    - tidy-up; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `HANDOVER.md`, "Engine proposals" (25 Dec).
36. Four work lines of the first morning were never worked on (kills-v2, barriers-v2, attacks-v2, sim-v2).
    - tidy-up; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page. Their heads are on `cc/m-*`.
    - Source: `HANDOVER.md`, "Not in it" (25 Dec).
37. Six red teams were stopped with no report; their tools and logs are in `out/rt-*`.
    - tidy-up; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `HANDOVER.md`, "Lost or never started" (25 Dec).
38. The second Rust oracle for the late fee (`a6-oracle`) was left unfinished.
    - tidy-up; 1-2 / engine and tools; done later. Version 3 built its own oracle (`v3/join/INSPECT.md`).
    - Source: `HANDOVER.md`; `a6-oracle/FOR-INSPECTOR.md`.
39. Commit `83c3ed1` holds twelve planted errors and must not be built.
    - tidy-up; 1-2 / engine and tools; done later. Reverted by `a05ac84`; an inspector confirmed nothing survives.
    - Source: `HANDOVER.md` (25 Dec).
40. The year was compared with the oracle for one seed only; seeds 9001 and 9002 were not rerun.
    - machine; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `HANDOVER.md` table; `oracle-year/INSPECT.md` "Not checked".
41. A test (`without_a_world_flag_generate_and_run_make_the_default_world`) failed once under load.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `oracle-year/INSPECT.md`, "Not checked".
42. Test tooling decision: links inside a run directory protect what they lead to at any depth, a link back to a holding directory refuses every `--out` there, and unrelated run directories are not searched.
    - decision waiting on the owner; 1-2 / engine and tools; **OPEN AND UNOWNED**. Merged. `DECISIONS-FOR-REVIEW.md` says these are not listed there.
    - Source: `fix-export/REPORT.md`, "Decisions for Julian to look at".
43. Test tooling decisions of the fix-files lane: length compared before every push, `run` refuses beside a leftover file, lines marked `[x]`.
    - decision waiting on the owner; 1-2 / engine and tools; **OPEN AND UNOWNED**. Merged. Not listed in the register.
    - Source: `fix-files/REPORT.md`, "Decisions for Julian to look at".
44. Test tooling decisions of the fix-life lane: which older evidence a refused case brings back, and `attack power --case` may lose its new scratch.
    - decision waiting on the owner; 1-2 / engine and tools; **OPEN AND UNOWNED**. Merged. Not listed in the register.
    - Source: `fix-life/REPORT.md`, "Decided for Julian" (25 Dec).
45. Test tooling decisions of the oracle-year lane: what a case reports when a run ends with an error, and a renamed design row.
    - decision waiting on the owner; 1-2 / engine and tools; **OPEN AND UNOWNED**. Merged. Not listed in the register.
    - Source: `oracle-year/REPORT.md`, "Decisions for Julian".
46. Accepting the savepoint repair meant room for three images and reliance on a later directory sync.
    - decision waiting on the owner; 1-2 / engine and tools; done later. Done later: ruled (`first-commit/FOR-INSPECTOR.md`, D-189 to D-192).
    - Source: `prop-first-commit/REPORT.md`, "For Julian".
47. Five test gaps of the fix-life lane: the default wait, the lock order of `attack --record`, the quiet limit at release and long, the barrier lives' time, and a guard in `sim`.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. `card-year-next/REPORT.md` says inspectors' non-blocking findings were not worked on.
    - Source: `fix-life/INSPECT.md`, N1 to N5 (25 Dec).
48. In `one_suite`, an error while old scratch is tidied away drops the report of a replay that ended.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `fix-life/INSPECT.md`, N6.
49. Three `proof-sim` tests of the power suite were not finished by the inspector.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. `HANDOVER.md` reports a later whole run of the suite (2,477 passed), but not these three by name.
    - Source: `fix-life/INSPECT.md`, "Not checked".
50. A false refusal (`CARD-E-FOREIGN-FILE`) follows a `compare` killed inside a kill run.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Same area as B-099. No entry names this case.
    - Source: `fix-files/INSPECT.md`, N1.
51. `shorten.sh` with its default plan shows nothing.
    - tidy-up; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `fix-files/INSPECT.md`, N2.
52. The design states one open window: a file cut between the length check and the write, or bytes changed without a change of length.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. Stated in proof design 13.2 as open. No repair planned.
    - Source: `fix-files/INSPECT.md` N3; `fix-files/REPORT.md` "Left open".
53. The cost of looking at a file's length for each push was never measured.
    - machine; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `fix-files/REPORT.md`, "Not verified".
54. The error-case test of the year holds only the words "epochs compared", not that no epoch is stated.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `oracle-year/INSPECT.md`, N1.
55. Proof design 9.2 says more than the code does about which error a case reports.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `oracle-year/INSPECT.md`, N2.
56. No test holds that `rerun.sh` stops when its directory cannot be removed.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `mutants-clean/INSPECT.md`, finding 2 (28 Dec).
57. No test notices if the removal follows a link.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `mutants-clean/INSPECT.md`, finding 3 (28 Dec).
58. Not checked for the mutants repair: cargo 1.100, a real clock step (break B-096), B-017, B-051, a suite killed with SIGKILL, two `rerun.sh` at once.
    - machine; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `mutants-clean/INSPECT.md`, "Not checked"; `mutants-main/REPORT.md`.
59. A sentence in `AGENTS.md` about clearing stale build output was proposed.
    - text; 1-2 / engine and tools; done later. Done: the sentence is in `AGENTS.md` on `cc/card-year` (`agents-clean/REPORT.md`).
    - Source: `mutants-clean/FOR-INSPECTOR.md`, "For Julian".
60. The export design still says each directory is listed once, though a run directory can be listed again.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. Still in the proof design on `cc/card-year`. No later page.
    - Source: `fix-export/INSPECT-5.md`, F6.
61. The first test of the export promise is broad: any directory mounted twice on the way ends it.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. The notes do not show a change.
    - Source: `fix-export/INSPECT-5.md`, F5.
62. Export texts: a `/proc` path turned a fault into a demand, mounts at the time of the command, and a missing condition.
    - text; 1-2 / engine and tools; done later. Lines 009 and 1142 and the design on `cc/card-year` now carry the conditions (`land-fix-export`).
    - Source: `fix-export/INSPECT-5.md`, F1, F2, F4.
63. Some export lines and plants were never shown able to fail by an inspector, and `export` on a file system that ignores case is not refused by name.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Case is recorded in proof design 13.2 as not attacked.
    - Source: `fix-export/INSPECT.md`, `INSPECT-4.md` "Not checked"; `fix-export/REPORT.md` N4.
64. The links-inside-directories code had no inspection at the time of the report.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Later inspections 2 to 5 read the lane; no page says this part was closed.
    - Source: `fix-export/REPORT.md`, "Not verified".
65. The export mount test needs `unshare` and user namespaces. It was never run on the WSL2 machine, and the design does not say the gate needs them.
    - machine; 1-2 / engine and tools; **OPEN AND UNOWNED**. The test now reports unavailable (D-199). The WSL2 run is still missing.
    - Source: `fix-export/INSPECT-3.md`, section 3 (25 Dec).
66. Three items for a break entry after landing the export fix: the order of refusals 1156 and 1005, a silent 742, and standard output at step 1.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. The notes do not show a later entry.
    - Source: `land-fix-export/INSPECT-3.md` (29 Dec).
67. Refusals for want of memory and `images/` that cannot be listed were never tried as a pair.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `land-fix-export/INSPECT-2.md`, `INSPECT-3.md` "Not verified".
68. The design holds step 1 of `run` twice in two versions.
    - tidy-up; 1-2 / engine and tools; done later. `cc/card-year` now has the step line once (branch check).
    - Source: `fix-export/REPORT.md`, "For the coordinator".
69. Plant RUN-175 does not turn its test red; a sister test holds the line. The `proof-sim` file list is short.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `card-year-next/REPORT.md`, `INSPECT-MERGE.md`.
70. The merged card year tree of 25 December had no inspection as a whole.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. Later merge inspections (`INSPECT-MERGE.md`, `INSPECT-MERGE-RUNS.md`) read the merge; no page names a whole-tree inspection.
    - Source: `card-year-next/REPORT.md` "Open"; `HANDOVER.md`.
71. The reference machine owes the measurements (`rerun.sh`), the rest of the long tier, the full packaging dry run and the long `nanocrick-dst` property suite.
    - machine; 1-2 / engine and tools; **OPEN AND UNOWNED**. Ruled as owed. Nothing shows it was run.
    - Source: `rulings/RULINGS-LIST.md` 6.6 (28 Dec); D-200.
72. `BREAKS.md`, "Surviving mutants", still cites the run at `8bbba11`.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. The other half of 6.7 (proof design 13.2) is done on `cc/card-year`.
    - Source: `rulings/RULINGS-LIST.md` 6.7.
73. Laptop changes to undo: a `rustup` component added by mistake, and scratch worktrees that can go.
    - tidy-up; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `rulings/RULINGS-LIST.md` "Changes to your laptop" (28 Dec).
74. Fast-forward of `cc/card-year`, landing fix-export, merging the workflow document, and two `AGENTS.md` sentences.
    - tidy-up; 1-2 / engine and tools; done later. Done: all are in `cc/card-year` (`69f3dbac`, `30ce9e8f`, `17ac6a31`).
    - Source: `rulings/RULINGS-LIST.md` 6.1 to 6.4.
75. The rules source list grades the card network manual from a summary.
    - source not read; 1-2 / engine and tools; in the plan. Version 6 and 7 texts add a "read as text" grade.
    - Source: `rules-cite-port/NOTES.md`; `v7/RULINGS-V7.md` source section (30 Dec).
76. Sources behind the pages were not opened: ISO, Mastercard by script, the EMVCo and W3C specifications, Appendix M1, 90 FR 57890, 91 FR 80837, comments 52(b)(1)(ii)-1 and -2, 52(b)(2), 7(b)(6), 1026.6 and 1026.9, state law.
    - source not read; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page. The court orders were opened later.
    - Source: `rules-cite-port/NOTES.md` "Not opened by me"; `cite-regz/REPORT.md` 7 (22 to 28 Dec).
77. Nobody searched for an official text published since the vacatur that states the late fee amounts in force.
    - source not read; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page. The text says "read here".
    - Source: `rules-cite-port/NOTES.md` (28 Dec).
78. Seven questions where Regulation Z would change behaviour.
    - decision waiting on the owner; 1-2 / engine and tools; done later. Ruled 28 Dec (`rulings/RULINGS-LIST.md` head; `v3/RULINGS-V3.md`).
    - Source: `rules-cite-fixes/REPORT.md` "For Julian"; `rulings/RULINGS-LIST.md` 3.1.
79. Decide how to handle dirty marking after a tick or the block directory before work on growth, and say in `RESULTS.md` how much of the time is the commit.
    - decision waiting on the owner; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page. `prop-tickdirty` is an untested snapshot.
    - Source: `cold-reader/REPORT.md` item 1 (25 Dec).
80. Say in the design (HLD section 5) that the card year proves the handler path and ordering, and leaves ownership to the conformance matrix, or say where a second writer comes.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. Partly: version 5 has a second writing operator (`v5/RULINGS-V5.md`). The HLD wording is not shown changed.
    - Source: `cold-reader/REPORT.md` item 2.
81. Narrow the HLD goal and P7 to what was shown.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. The README half is done (`readme-truth/PLAN.md` rows 22 and 27). The HLD is not shown changed.
    - Source: `cold-reader/REPORT.md` item 3.
82. The README should list open engine breaks by number.
    - text; 1-2 / engine and tools; done later. `readme-truth/PLAN.md` section 1: all are named.
    - Source: `cold-reader/REPORT.md` item 4.
83. The head revision should have recorded suite rows.
    - machine; 1-2 / engine and tools; done later. `readme-truth/RUNS.md`, `results-29-dec/RUNS.md`.
    - Source: `cold-reader/REPORT.md` item 5.
84. The README should say the process kills itself, with one recorded external run.
    - text; 1-2 / engine and tools; done later. `readme-truth/PLAN.md` row 25; `RUNS.md`.
    - Source: `cold-reader/REPORT.md` item 6.
85. A sentence should move into README step 5.
    - text; 1-2 / engine and tools; done later. `readme-truth/PLAN.md` row 31.
    - Source: `cold-reader/REPORT.md` item 7.
86. Decide whether a silent decline at the seventeenth request in an hour is acceptable, and whether claim C4 should read "partial".
    - decision waiting on the owner; 1-2 / engine and tools; **OPEN AND UNOWNED**. A README line was added (`readme-truth/PLAN.md` row 24). The decision is not recorded.
    - Source: `cold-reader/REPORT.md` item 8.
87. Claims that are intended and not met in proof design 13.2 have no `[ ]` or `[D]` requirement line.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page answers it.
    - Source: `cold-reader/REPORT.md` item 9.
88. Decide on an `AGENTS.md` rule for editing `oracle/`, and on a third reading of the rules.
    - decision waiting on the owner; 1-2 / engine and tools; **OPEN AND UNOWNED**. `readme-truth/PLAN.md` row 34 says left. Later versions add independent models.
    - Source: `cold-reader/REPORT.md` item 10.
89. No document says who the adversary is.
    - decision waiting on the owner; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `cold-reader/REPORT.md` item 11.
90. Decide whether a forward jump in request numbers may end an account for the run.
    - decision waiting on the owner; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `cold-reader/REPORT.md` item 12.
91. Decide whether the January digest is a promise.
    - decision waiting on the owner; 1-2 / engine and tools; done later. `rulings/RULINGS-LIST.md` 2.6; D-205: digests of versions 1 and 2 must not move.
    - Source: `cold-reader/REPORT.md` item 13.
92. The settlement index is not checked in release builds.
    - test gap; 1-2 / engine and tools; **OPEN AND UNOWNED**. The rule wording reached `main` (D-204, RT-083). A release check is not shown.
    - Source: `cold-reader/REPORT.md` item 14.
93. The sentence "no verdict depends on speed" in the design is false.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page changes the sentence.
    - Source: `cold-reader/REPORT.md` item 15.
94. HLD section 9 row 3 says the fast tier attacks every claim at reduced scale; it does not.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `cold-reader/REPORT.md` item 16.
95. Requirement WIRE-121 allows two outcomes for one input.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `cold-reader/REPORT.md` item 17.
96. Requirement WIRE-008 says "shall accept" for a range the pipeline partly refuses.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `cold-reader/REPORT.md` item 18.
97. Two permissions let a conforming checker or program do less than meant.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `cold-reader/REPORT.md` item 19.
98. The proof design cites code line numbers and call order.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `cold-reader/REPORT.md` item 20.
99. Some design pages are too large to read in one pass.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `cold-reader/REPORT.md` item 20.
100. `BREAKS.md` names reviewers as people.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `cold-reader/REPORT.md` item 20.
101. Claim ids R4, R6 and R12 to R14 appear only in a table.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `cold-reader/REPORT.md` item 20.
102. Design pages hold process notes and history sentences.
    - text; 1-2 / engine and tools; **OPEN AND UNOWNED**. No later page.
    - Source: `cold-reader/REPORT.md` item 20.

### Version 3: late fee and overtaken payments

103. The `fast` test tier takes about 14 minutes where the design allows 5.
    - machine; version 3; in the plan. RULINGS-V3 says: measure on the main PC alone at handoff. The owner said slow tests are not a worry now (`v6/RULINGS-V6.md`, D-201).
    - Source: `v3/L5/FOR-INSPECTOR.md`, "Text" 1; `v3/RULINGS-V3.md`, last section (30 Dec).
104. The test of PROOF-412 still passes when five of the ten suites are no longer required to pass.
    - test gap; version 3; in the plan. Verdict FIX. The fix round of L5 is owed. This page was still being written.
    - Source: `v3/L5/INSPECT.md`, "Blocking" 1 (30 Dec).
105. Proof design 11.4 and 13 still say seven streams, 28 cases, versions 1 and 2.
    - text; version 3; in the plan. `v3/RULINGS-V3.md` sends these to the closing lane L6 (`v3/PLAN.md` L6), which has not run yet.
    - Source: `v3/L5/FOR-INSPECTOR.md`, "Text" 2.
106. Proof design 13.2 says the late fee allocation claim is "Not attacked"; it is attacked now.
    - text; version 3; in the plan. `v3/RULINGS-V3.md` sends these to the closing lane L6 (`v3/PLAN.md` L6), which has not run yet.
    - Source: `v3/L5/FOR-INSPECTOR.md`, "Text" 3.
107. Proof design 5.5 is silent on stream F0 and the version 3 lines.
    - text; version 3; in the plan. `v3/RULINGS-V3.md` sends these to the closing lane L6 (`v3/PLAN.md` L6), which has not run yet.
    - Source: `v3/L5/FOR-INSPECTOR.md`, "Text" 4.
108. The table of mutants in proof design 11.2 names none for the three checks of `run`.
    - text; version 3; in the plan. `v3/RULINGS-V3.md` sends these to the closing lane L6 (`v3/PLAN.md` L6), which has not run yet.
    - Source: `v3/L5/FOR-INSPECTOR.md`, "Text" 5.
109. "A payment is taken out of turn at R=2" can be read two ways.
    - text; version 3; in the plan. `v3/RULINGS-V3.md` sends these to the closing lane L6 (`v3/PLAN.md` L6), which has not run yet.
    - Source: `v3/L5/FOR-INSPECTOR.md`, "Text" 6.
110. The wording of the `cycle_late_fee` mutant needs saying when the fee is cleared.
    - text; version 3; in the plan. `v3/RULINGS-V3.md` sends these to the closing lane L6 (`v3/PLAN.md` L6), which has not run yet.
    - Source: `v3/L5/FOR-INSPECTOR.md`, "Text" 7.
111. The mutant report calls one check "silent" where for two mutants it is a case that has to pass.
    - text; version 3; in the plan. `v3/RULINGS-V3.md` sends these to the closing lane L6 (`v3/PLAN.md` L6), which has not run yet.
    - Source: `v3/L5/FOR-INSPECTOR.md`, "Text" 8.
112. Requirement lines of the suite `errors` (PROOF-935 to 954, 1110 to 1119, 1160, 1161) and PROOF-269, 407 are `[ ]`, and ENGINE-RUN-113.
    - test gap; version 3; in the plan. Given to L6 (not run). PROOF-269 is `[x]` on `cc/v3-attacks`.
    - Source: `v3/TODO.md`, "For L6"; `card-year-next/REPORT.md` "Open".
113. A comment in `src/proof/compare/payments.rs` still says "both rules versions".
    - tidy-up; version 3; in the plan. Given to L6.
    - Source: `v3/TODO.md`, "For L6".
114. Rules lines INV-036, INV-037 and STMT-064 are exercised but still `[ ]`.
    - test gap; version 3; in the plan. L6 sets markers (`v3/PLAN.md` L6).
    - Source: `v3/join/FOR-INSPECTOR.md`, "Not verified" (29 to 30 Dec).
115. PROOF-1072, 1079, 1081 and 1182 are defended only by the author's own plants.
    - test gap; version 3; in the plan. Given to the whole-diff inspection (L6).
    - Source: `v3/TODO.md`, "From the inspection of the comparison lane" (29 Dec).
116. Stated values are complete for today's text only: a new sentence or a removed value goes unnoticed (PROOF-1070).
    - test gap; version 3; **OPEN AND UNOWNED**. No lane named.
    - Source: `v3/TODO.md`, L4b section; `v3/join/FOR-INSPECTOR.md`.
117. An inspector's model script (`stated.py`) lacks case T13 and exits 1 on the text as it stands.
    - tidy-up; version 3; **OPEN AND UNOWNED**. "Whoever next uses it adds T13". No lane.
    - Source: `v3/TODO.md`, L4b section (29 Dec).
118. Comparison lane follow-ups: a plant that credits a payment seven or more behind must be caught by the checker.
    - test gap; version 3; done later. `v3/join/INSPECT.md`, T13: sound.
    - Source: `v3/TODO.md`, L4b section.
119. Test gaps of the closure check: judged-barrier count, totals one cent low, `PAST_DUE` removed, payments 8 or more behind.
    - test gap; version 3; done later. `v3/L5/FOR-INSPECTOR.md`, gaps a to d, caught by plants.
    - Source: `v3/TODO.md`, last section (30 Dec).
120. PROOF-1179 is defended only by its author's plant.
    - test gap; version 3; **OPEN AND UNOWNED**. L5 added plants of its own; no inspector plant has turned it red. No lane named.
    - Source: `v3/TODO.md`, last section (30 Dec).
121. The whole leg passes in a git clone but a plain `git archive` copy fails 4 tests.
    - tidy-up; version 3; **OPEN AND UNOWNED**. A note to inspectors only. No lane.
    - Source: `v3/TODO.md`; `v3/join/INSPECT.md` 7 (30 Dec).
122. The oracle suite holds report totals in 7 cases and lines in 3; all other report lines, with all 17 overtaken cases, are unheld.
    - test gap; version 3; **OPEN AND UNOWNED**. No page shows a change. No lane named for it.
    - Source: `v3/TODO.md`; `v3/join/INSPECT.md` 5 (30 Dec).
123. The plants of the join ran against six test targets only, not matrix, kill, errors, barriers, sim, world, ops, settle or the oracle package.
    - test gap; version 3; **OPEN AND UNOWNED**. No later page.
    - Source: `v3/join/FOR-INSPECTOR.md`, "Not verified".
124. The suites `sim`, `power`, `barriers`, `engine` and `external` run no version 3 stream.
    - test gap; version 3; **OPEN AND UNOWNED**. Planned that way, by design. Nothing adds them later.
    - Source: `v3/PLAN.md` (28 Dec); proof design 13.2.
125. Rules lines cited by no oracle test (among them WIRE-013, 143, STMT-063, 064, 075, 101 and INV lines).
    - test gap; version 3; **OPEN AND UNOWNED**. No page shows citations added for all of them.
    - Source: `v3/INSPECT-ORACLE.md` (28 Dec); `v3/L2/NOTES.md` A (PROOF-1065 to 1067).
126. Version 3 was never run at scale `long`; 90 mutants were not all rerun.
    - machine; version 3; in the plan. For the second machine; L6 records `RESULTS` rows at release (`v3/PLAN.md` L6).
    - Source: `v3/L5/FOR-INSPECTOR.md`, "Runs" and "Not verified".
127. Findings of the pipeline inspection: false breaks in `check`, a version 3 manifest without fee amounts, fee look-back past cycle 12, no allocation test, no mutant at version 3.
    - test gap; version 3; done later. Closed by L4a, the join and L5 (`v3/join/INSPECT.md`, `v3/L5/FOR-INSPECTOR.md`).
    - Source: `v3/L3b/INSPECT.md`; `v3/TODO.md` "For L4a", "For L4b / L5".
128. No test names ENGINE-RUN-201 before the join, and it held by command only.
    - test gap; version 3; done later. Done later: `v3/join/INSPECT.md` "RUN-201 needed no code" and has a test.
    - Source: `v3/TODO.md`, world fix round.
129. L1, L2 and world inspection findings (L1 2 to 23, text findings, twelve missed world plants, L2-inspect ten, L4a ten survivors, L4b calendar and module findings).
    - test gap; version 3; done later. Closed: `v3/L2/NOTES.md` A, G, H; `v3/L3c/FIXES.md`; `v3/L3c/INSPECT-2.md`; `v3/join/INSPECT.md`; `v3/L4b/INSPECT-2.md`.
    - Source: `v3/L1/INSPECT.md`, `v3/INSPECT-TEXT.md`, `v3/L3c/INSPECT.md`, `v3/L2-inspect/INSPECT.md`, `v3/L4a/INSPECT.md`, `v3/L4b/INSPECT.md`.
130. Two agency notices on late fee thresholds stay out of the source list until someone opens them.
    - source not read; version 3; **OPEN AND UNOWNED**. Register entry D-217 only. No one is asked to open them.
    - Source: `v3/L1/NOTES.md`; D-217.
131. Whether any other law applies to a late fee when little is owed.
    - decision waiting on the owner; version 3; in the plan. Register, for the specialist.
    - Source: `sk-refunds/REVIEW.md` section 4 (30 Dec); `DECISIONS-FOR-REVIEW.md` "Open" 7.

### Version 4: expiry of a hold

132. The version 3 line (`cc/v3` head `80e9dedc`) is merged on `cc/v4-v3` but not yet in `cc/v4`, `cc/v5` or `cc/card-year`.
    - tidy-up; version 4; in the plan. `v4/TODO.md` names the fast-forward of `cc/v4`, and says later lines get it by their merges.
    - Source: `v4/TODO.md`, last section; `v4/v3-merge/INSPECT.md` (30 Dec); branch check 30 Dec.
133. The release settlement test must be added to the card-year leg in `AGENTS.md` (ENGINE-SETTLE-087 is only tested in release).
    - test gap; version 4; in the plan. Ruled yes. The line is not yet in `AGENTS.md` on any branch checked. `v4/TODO.md` gives the place. The register still calls it unanswered (D-206).
    - Source: `v4/TODO.md`, "Julian, 30 December" (30 Dec).
134. The proof lanes also add an attack case for ENGINE-SETTLE-087.
    - test gap; version 4; in the plan. Proof lanes of version 4.
    - Source: `v4/TODO.md`, pipeline inspection (29 Dec).
135. `world-design.md` 8.3 cites step 4 of 8.1 for a refusal that is step 5.
    - text; version 4; **OPEN AND UNOWNED**. The world lane has finished. No page shows the fix.
    - Source: `v4/TODO.md`, world lane; `v4/text-inspect/INSPECT-2.md`.
136. Step 4 of engine design 5.4 does not list the run constants, so PROOF-429 holds only by the code.
    - text; version 4; **OPEN AND UNOWNED**. "A text lane states it". No text lane is named.
    - Source: `v4/TODO.md`, after the pipeline fix round (29 Dec).
137. A flush of standard error in `end_holds` turns no test red.
    - test gap; version 4; **OPEN AND UNOWNED**. No lane named.
    - Source: `v4/TODO.md`, pipeline inspection (29 Dec).
138. PROOF-1194 and 1196 say "4 or higher" of things version 5 and stand-in change.
    - text; version 4; in the plan. "The area that changes them bounds them." ENGINE-OPS-055 is bounded by the version 5 text.
    - Source: `v4/TODO.md`, "For later areas".
139. The independent Python model at version 4 needs `HOLD_DAYS` before its comparison runner works.
    - test gap; version 4; **OPEN AND UNOWNED**. No judge lane is shown run.
    - Source: `v4/TODO.md`, "For the judge of the oracle".
140. The oracle cannot hold LIFE-034 to 036.
    - test gap; version 4; in the plan. Checker lane of version 4.
    - Source: `v4/TODO.md`, oracle lane.
141. LIFE-003 is open because no flag or named set makes a version 4 manifest.
    - test gap; version 4; in the plan. "For the report lane".
    - Source: `v4/TODO.md`, after the joining step (29 Dec).
142. LIFE-004 and the pipeline half of the join lines.
    - test gap; version 4; done later. Marked at the join (`v4/join/INSPECT.md`).
    - Source: `v4/TODO.md`, oracle and join sections.
143. With `HOLD_DAYS` and `RUN_TAG` both 0, the pipeline and oracle name different settings (PROOF-1065, 1205).
    - test gap; version 4; in the plan. Comparison lane of version 4 settles it.
    - Source: `v4/TODO.md`, proof lanes and pipeline inspection (29 Dec); D-208.
144. One rule for when a line is marked `[x]` on the tables before the checker follows (LIFE-027 to 033 against INV-030).
    - decision waiting on the owner; version 4; in the plan. Whole-diff inspection of version 4 decides.
    - Source: `v4/TODO.md`, pipeline inspection.
145. The preamble sentence "a version that the program does not follow yet" can be read per program or per command; one reading would close about 20 lines again.
    - decision waiting on the owner; version 4; in the plan. Checker lane; "needs a decision first".
    - Source: `v4/TODO.md`, checker lane (30 Dec).
146. `BREAKS.md` B-105 needs one sentence, because its guard test stays green with the fix removed.
    - text; version 4; in the plan. First version 4 proof lane.
    - Source: `v4/TODO.md`, after the joining step (29 Dec).
147. At version 4 `check` reports violations on correct runs, because it ignores payments, late fees and `EXPIRED`.
    - test gap; version 4; in the plan. Checker lane of version 4.
    - Source: `v4/TODO.md`, after the joining step; D-207.
148. Requirement lines to close once the checker follows version 4 (PROOF-175, 183 to 186, 190, 191, 545, 1013, 174, 586 to 591, 644, 1056, 1171, 1174) and nine "closed but empty" lines to read again.
    - test gap; version 4; in the plan. Checker lane.
    - Source: `v4/TODO.md`, checker lane (30 Dec).
149. `attack invariants --case` has no floors, so a version 4 fixture would pass in silence.
    - test gap; version 4; in the plan. Checker lane.
    - Source: `v4/TODO.md`, checker lane.
150. `EdgeStream` passes no term and asks for statements only at version 3.
    - test gap; version 4; in the plan. Checker lane.
    - Source: `v4/TODO.md`, checker lane.
151. When the checker follows version 4, raise `FOLLOWED`, change two tests, the README and one message.
    - tidy-up; version 4; in the plan. Checker lane.
    - Source: `v4/TODO.md`, checker lane.
152. A difference named by version 2 fields in the message of `attack oracle` turns no test red.
    - test gap; version 4; in the plan. Checker lane.
    - Source: `v4/TODO.md`, checker lane, last bullet.
153. The reports print `?` for `EXPIRED`, name neither `AFTER_END` nor its count, and `report statements` leaves out payments and late fees.
    - test gap; version 4; in the plan. Report lane.
    - Source: `v4/TODO.md`, "For the report lane".
154. WIRE-013: the `rules` line is printed at version 2 only (PROOF-582 open).
    - test gap; version 4; in the plan. Report lane.
    - Source: `v4/TODO.md`, report lane.
155. No rule rejects an unknown state or an unused flag bit.
    - test gap; version 4; **OPEN AND UNOWNED**. No later page.
    - Source: `v4/text/FOR-INSPECTOR.md` (not verified, 13.2).
156. The join did not trace the checker violations one by one, and one plant on the term value cannot be noticed.
    - test gap; version 4; **OPEN AND UNOWNED**. No later page.
    - Source: `v4/join/FOR-INSPECTOR.md`, "Not verified".
157. The version 4 text has 45 proof lines with no second reader, and two models with one source.
    - test gap; version 4; **OPEN AND UNOWNED**. The text inspection read it; no page says these lines got a second reader.
    - Source: `v4/text/FOR-INSPECTOR.md`.
158. No attack suite over version 4 is run as a command except `oracle` and `invariants`, and the 17 ignored tests were never run by the version 4 lanes.
    - machine; version 4; **OPEN AND UNOWNED**. No lane owns the run.
    - Source: `v4/TODO.md`, after the joining step; `v4/v3-merge/INSPECT.md` (30 Dec).
159. The cost of the look at all approvals on each closing day was not measured.
    - machine; version 4; done later. `v4/pipe/NOTES.md`: about 20 ms per closed day.
    - Source: `v4/TODO.md`, pipeline lane; D-218.
160. The set `expiry` and mutation kind 46 were never generated; their counts were hand estimates.
    - test gap; version 4; done later. `v4/join`: first end to end run of `expiry`.
    - Source: `v4/TODO.md`, world lane.
161. World inspection survivors 17, 23 and 28, two false sentences and test names; pipeline finding 1 (`--fresh` deletes then refuses).
    - test gap; version 4; done later. `v4/world/FIXES.md`, `v4/pipe/FIXES.md` (B-105).
    - Source: `v4/world/INSPECT.md`, `v4/pipe/INSPECT.md`.
162. Text points of the card year readme (versions 1 and 2 only) and the premise of TICK-031.
    - text; version 4; done later. Join and the text commit after the inspection.
    - Source: `v4/text/FOR-INSPECTOR.md`, `text-inspect/INSPECT-2.md`.
163. Ten lines marked `[x]` were false after the version 3 merge into version 4.
    - test gap; version 4; done later. Commits `d1ccdc0d`, `d0df0f08`, `30a3fac8`, `775a21ee` on `cc/v4-v3`.
    - Source: `v4/v3-merge/INSPECT.md` (30 Dec).

### Version 5: request limit and the change in mid-year

164. No oracle test compares a request number across 32,768, and `vectors.json` has no number above it.
    - test gap; version 5; in the plan. Joining step or first proof lane.
    - Source: `v5/TODO.md`, oracle and pipeline sections (30 Dec).
165. No version 5 test gives two bad settings at once, checks `last_statement`, or repeats an epoch after a `LIMIT_SET`.
    - test gap; version 5; in the plan. Joining step or first proof lane.
    - Source: `v5/TODO.md`, oracle section.
166. One oracle test name promises more than it checks, and comments cite wrong section numbers.
    - tidy-up; version 5; in the plan. Joining step or first proof lane.
    - Source: `v5/TODO.md`, oracle section.
167. PROOF-206, 597, 1065, 1205 and 1206 stay `[ ]` until the join.
    - test gap; version 5; in the plan. The join marks them.
    - Source: `v5/TODO.md`; `v5/RULINGS-V5.md` 30 Dec.
168. PROOF-530, 711 and 540 need new wording for a partition of four (a split of the run into four stages).
    - text; version 5; in the plan. Join's text commit.
    - Source: `v5/TODO.md`, pipeline sections.
169. RUN-210, 225 and 226 stay open until a version 5 manifest exists; RUN-144 is marked `[x]` ahead of the program.
    - test gap; version 5; in the plan. The join.
    - Source: `v5/TODO.md`; `v5/RULINGS-V5.md`.
170. Real version 5 directories, `apply_version`, allocation at version 5 and `attack mutants` wait for the join.
    - test gap; version 5; in the plan. Join and proof lanes. No join page yet.
    - Source: `v5/TODO.md`, pipeline inspection; `v5/text/FOR-BUILDERS.md` part B.
171. The harness plans partitions of three only.
    - test gap; version 5; in the plan. Join (`v5/pipe/FOR-INSPECTOR.md` "For the join").
    - Source: `v5/RULINGS-V5.md`, 30 Dec.
172. Code in `src/proof` asks `version() == 2` alone in four files, for versions 3 to 5.
    - test gap; version 5; in the plan. The proof lanes of version 5.
    - Source: `v5/text/FOR-BUILDERS.md`.
173. Tests use 5 as the unknown rules version; they must move.
    - test gap; version 5; in the plan. Code lanes of version 5.
    - Source: `v5/text/FOR-BUILDERS.md` A4.
174. Two plants (I45, I46) in `src/world/check.rs` survive; they were left to the world lane.
    - test gap; version 5; **OPEN AND UNOWNED**. The world lane has handed back (`v5/world/FOR-INSPECTOR.md`). No page shows them closed.
    - Source: `v5/TODO.md`, pipeline fix round (30 Dec).
175. `check_partitions` hashes the stream up to two more times; not measured on a year.
    - machine; version 5; in the plan. "Measure with the fast-tier timing".
    - Source: `v5/TODO.md`, pipeline fix round.
176. A partition of four over an unknown rules version now exits 65; say so where a reader could trip on it.
    - text; version 5; in the plan. Named for RESULTS or decisions at the join.
    - Source: `v5/TODO.md`, pipeline fix round; D-212.
177. Version 5 runs four processing stages where the engine design says one to three.
    - text; version 5; in the plan. Register, for the engine documents' owner. `card-year-design.md` also says three.
    - Source: `v5/RULINGS-V5.md`, 29 Dec; D-214.
178. Eleven forks of the version 5 text and fork 12 (exit codes with `--life-record`) wait on the owner.
    - decision waiting on the owner; version 5; in the plan. Working readings, listed in the register.
    - Source: `v5/RULINGS-V5.md`; `v5/text/FOR-INSPECTOR.md` (29 Dec).
179. A record that cannot be addressed to an account is treated as refused; the text is silent.
    - text; version 5; in the plan. Register.
    - Source: `v5/pipe/FOR-INSPECTOR.md`; D-213.
180. A test line "July 2028" was read as 1 July up to 1 August.
    - decision waiting on the owner; version 5; in the plan. Register.
    - Source: `v5/world/FOR-INSPECTOR.md`; D-215.
181. `CARD` scratch byte, OPS-061 and OPS-064 are silent in the pipeline notes.
    - test gap; version 5; **OPEN AND UNOWNED**. D-213 covers part. No lane named for the rest.
    - Source: `v5/pipe/FOR-INSPECTOR.md`, "Not verified".
182. The run summary shows response 5 and state 4 as `?`.
    - test gap; version 5; in the plan. Report lane.
    - Source: `v5/world/FOR-INSPECTOR.md`.
183. The test at line 282 runs at version 2 only, plant 52 cannot be noticed, the mutation pin was not made by Python, and the 17 ignored tests were not run.
    - test gap; version 5; **OPEN AND UNOWNED**. No lane named. World inspection of version 5 is not in the notes.
    - Source: `v5/world/FOR-INSPECTOR.md`, "Not verified".
184. Marker PROOF-1263 belongs to a proof lane.
    - test gap; version 5; in the plan. Proof lanes of version 5.
    - Source: `v5/world/FOR-INSPECTOR.md`.
185. Nobody timed `attack change` and the 25 new matrix cells against the 5 minute tier.
    - machine; version 5; in the plan. Listed as open there; for the proof lanes.
    - Source: `v5/RULINGS-V5.md`, 29 Dec, "Open".
186. The text timing lines PROOF-1268 and 1300 are open.
    - test gap; version 5; in the plan. Proof lanes.
    - Source: `v5/text/NOTES.md`; `v5/text-inspect/INSPECT.md`.
187. `cargo fmt --check` and `cargo clippy` are not legs of the gate and the base fails both.
    - tidy-up; version 5; **OPEN AND UNOWNED**. "Nothing reformatted." No lane.
    - Source: `v5/RULINGS-V5.md`, 30 Dec; `v5/world/NOTES.md`, "Format and lint".
188. Text inspection findings 1 to 10 (switch wording, exit codes, unknown version 6, WIRE-020, RUN-136, vectors, WORLD-242 and 408, smaller points).
    - text; version 5; done later. `v5/text/FOR-INSPECTOR.md`, "Fix round". Finding 9 (three or four stages) is item D-214 above.
    - Source: `v5/text-inspect/INSPECT.md` (29 Dec).
189. The `check_partitions` regression (exit 64 for 65).
    - test gap; version 5; done later. Fix round `836f517e` (`v5/TODO.md`).
    - Source: `v5/TODO.md`, pipeline inspection (30 Dec).
190. The limit and stand-in pair (count the request and keep the network's answer) is written when stand-in lands.
    - decision waiting on the owner; version 5; in the plan. Written in the version 6 text (`v6/text/FOR-INSPECTOR.md`).
    - Source: `v5/RULINGS-V5.md`, "Working".
191. The old mid-year and other provisional-text inspections were not traced point by point to the rebuilt texts.
    - test gap; version 5; **OPEN AND UNOWNED**. No page does that tracing.
    - Source: `sk-mid-year-rule/INSPECT-A.md` 14 and 16 (25 Dec), for example.

### Version 6: stand-in

192. Two contradictions in old lines stop a code lane: WORLD-059, 127 and 171 (payload) and PROOF-186 (flags).
    - text; version 6; in the plan. Verdict DO NOT MERGE. A fix round was sent (notes commit `9f23afc5`, 13:06). No commit on `cc/v6-text` showed it at the time of the sweep.
    - Source: `v6/text-inspect/INSPECT.md`, "Blocking" (30 Dec).
193. Seventeen other findings of the version 6 text (measure for PROOF-397, two meanings of "late", output of PROOF-1323, missing oracle entry for 1330, counts, preamble, row citations and more).
    - text; version 6; in the plan. Same fix round.
    - Source: `v6/text-inspect/INSPECT.md`, findings 3 to 19.
194. A mid-year change from version 5 to 6.
    - decision waiting on the owner; version 6; in the plan. `PLAN.md` version 16. The working reading keeps 4 to 5 only (D-076).
    - Source: `v6/RULINGS-V6.md`; `v6/text/FOR-INSPECTOR.md` fork 1; `DECISIONS-FOR-REVIEW.md` "Open" 3.
195. Stand-in forks: the 2 second timer, six generator settings, the `standin` set, 25 matrix cells, advices counted.
    - decision waiting on the owner; version 6; in the plan. Register.
    - Source: `v6/text/FOR-INSPECTOR.md`, forks (30 Dec).
196. Stand-in limits do not build up over an outage of several days.
    - decision waiting on the owner; version 6; in the plan. `PLAN.md` version 16.
    - Source: `v6/text/FOR-INSPECTOR.md`, forks.
197. Three things on the design method (LID) for the owner to look at.
    - decision waiting on the owner; version 6; in the plan. For the owner's review.
    - Source: `v6/text/FOR-INSPECTOR.md`, last section.
198. Version 6 has no Rust yet; builders must list the tests that take 6 as an unknown version.
    - test gap; version 6; in the plan. Code lanes after the move (`PLAN.md`, "What stays serial").
    - Source: `v6/text/FOR-INSPECTOR.md`; `v6/text/NOTES.md`.
199. Not verified for version 6: the stand-in digest is in Python only, WORLD-491 covers one request, floors of PROOF-1331 and 1337 are not computed, one author.
    - test gap; version 6; in the plan. Inspection done; code lanes.
    - Source: `v6/text/FOR-INSPECTOR.md`, "Not verified".
200. The second network's stand-in rules were read from a summary, not as text.
    - source not read; version 6; **OPEN AND UNOWNED**. No later page.
    - Source: `v6/text/FOR-INSPECTOR.md`, "Not verified".
201. The message timer table of the network is not in the public manual.
    - source not read; version 6; **OPEN AND UNOWNED**. No later page.
    - Source: `v6/text/NOTES.md`.
202. The proof and error test runs for versions 6 and 7 were queued, then withdrawn, and not run.
    - machine; version 6; **OPEN AND UNOWNED**. No lane named for the run.
    - Source: `v6/text/NOTES.md`; `v7/text/NOTES.md` (30 Dec).

### Version 7: reversal and clearing in parts

203. Ten forks of the version 7 text wait for the owner.
    - decision waiting on the owner; version 7; in the plan. Register.
    - Source: `v7/text/FOR-INSPECTOR.md` (30 Dec).
204. Is a purchase counted once per approval or once per settlement step (line L8)?
    - decision waiting on the owner; version 7; in the plan. Register. The text works per step.
    - Source: `v7/text/NOTES.md`; `DECISIONS-FOR-REVIEW.md` "Open" 4 (D-088).
205. The version 7 text is not inspected yet.
    - text; version 7; in the plan. `PLAN.md` step 3 and `TEXT-INSPECT-BRIEF.md`.
    - Source: `v8/RULINGS-V8.md` (30 Dec).
206. Version 7 must be brought onto version 6: the stand-in and parts pair, and lines bounded again.
    - tidy-up; version 7; in the plan. Step B, a later lane.
    - Source: `v7/RULINGS-V7.md`, "Working"; `v7/text/NOTES.md`.
207. Not verified for version 7: no Rust test run, some mutation kinds in Python only, floors of PROOF-1329 and 1330 not shown, no model for the X6 table, no pinned digest, 46 more streams not timed.
    - test gap; version 7; in the plan. Code lanes and the text inspection.
    - Source: `v7/text/FOR-INSPECTOR.md`, "Not verified".
208. `src/run/inputs.rs:55` prints a range of versions that breaks if there is a gap.
    - tidy-up; version 7; **OPEN AND UNOWNED**. Noted for a code lane, none named.
    - Source: `v7/text/NOTES.md` (30 Dec).
209. Choices away from the source (no renewal, one term, no extension, total reversal, part after final, term start at confirmation).
    - decision waiting on the owner; version 7; in the plan. Two terms and extension are `PLAN.md` version 13. The term start is a house rule with no plan line.
    - Source: `v7/RULINGS-V7.md`; `v7/text/FOR-INSPECTOR.md`.
210. Approval numbers 32 to 36 and byte 51 were claimed by two versions.
    - text; version 7; done later. Refunds take them; versions 6 and 7 leave them free (same page).
    - Source: `sk-refunds/RULINGS-REFUNDS.md`.

### Version 8: interest

211. The interest text was written without version 6 and is not inspected.
    - text; version 8; in the plan. `PLAN.md`: review each text as it lands; merges bring in 6 and 7.
    - Source: `v8/RULINGS-V8.md` (30 Dec).
212. A mid-year change into version 8.
    - decision waiting on the owner; version 8; in the plan. Working answer is no; register.
    - Source: `v8/RULINGS-V8.md`, "Working".
213. One rate per account, so 12 CFR 1026.53 (payment allocation) is not exercised.
    - decision waiting on the owner; version 8; in the plan. `PLAN.md` version 15.
    - Source: `HANDOVER.md` table; `rulings/RULINGS-LIST.md` 2.4.
214. Regulation Z 1026.7(b)(12) repayment estimates are left off.
    - decision waiting on the owner; version 8; in the plan. `PLAN.md` version 18.
    - Source: `v8/RULINGS-V8.md`.

### Version 9: merchant refunds

215. The refunds rules text has not started; it waits on the version 7 and 8 texts.
    - text; version 9; in the plan. `PLAN.md` step 3.
    - Source: `sk-refunds/RULINGS-REFUNDS.md` (30 Dec).
216. Which US refund authorization rule of the card network holds; the manual conflicts with itself.
    - decision waiting on the owner; version 9; in the plan. `PLAN.md` version 13; register for the specialist.
    - Source: `sk-refunds/REPORT.md`; `DECISIONS-FOR-REVIEW.md` "Open" 5 (D-143).
217. Whether any issuer splits old and new refunds.
    - decision waiting on the owner; version 9; in the plan. Register, for the specialist.
    - Source: `DECISIONS-FOR-REVIEW.md` "Open" 6 (D-147).
218. Fourteen refund questions taken as recommended; numbers 9, 10 and the refund rate are for the specialist first.
    - decision waiting on the owner; version 9; in the plan. Register.
    - Source: `sk-refunds/RULINGS-REFUNDS.md` (28 and 30 Dec).
219. Not verified: issuers that do not count a refund as a payment (no source), a reading of rule 2.13.2, a manual conflict, no model, a 15.8% figure from a summary, one issuer help page.
    - source not read; version 9; in the plan. Register and specialist review.
    - Source: `sk-refunds/REPORT.md`, "Not verified".
220. Not checked: the chargeback guide, other networks, rules 2.1, 2.2 and 3.8.4, state law, TILA, pending amendments, final texts of versions 6 to 8.
    - source not read; version 9; **OPEN AND UNOWNED**. No later page.
    - Source: `sk-refunds/REVIEW.md` section 8 (30 Dec).
221. Returned payments do not exist in the rules (silence 13).
    - decision waiting on the owner; version 9; **OPEN AND UNOWNED**. The revision does not cover it, and `PLAN.md` does not name it.
    - Source: `sk-refunds/REVIEW.md` section 6; `sk-refunds/REPORT.md` "Revision".
222. Other silences of the refunds draft (1 to 8, 10 to 12, 14).
    - text; version 9; done later. `sk-refunds/REPORT.md`, "Revision". Silence 9 carries no mark.
    - Source: `sk-refunds/REVIEW.md` section 6.
223. Disputes must not subtract a refund twice; a refund between two parts; taking back a refund sent in error.
    - test gap; version 9; in the plan. `PLAN.md` versions 11 and 14.
    - Source: `sk-refunds/REPORT.md`; `RULINGS-REFUNDS.md`.

### Version 10: front of the path

224. The front of the path text is being written and is not inspected.
    - text; version 10; in the plan. `PLAN.md` version 10, step 3. Author's notes: `fop/text/NOTES.md` (13:08).
    - Source: `fop/RULINGS-FOP.md` (28 to 30 Dec).
225. The plan puts acquirers in version 10; the rulings pages for the front of path and interest put them in 17.
    - text; version 10; in the plan. The pages conflict. `PLAN.md` step 2, the version map, fixes order and numbers. `sk-entry-limits/REPORT.md` puts banks first as a version of its own.
    - Source: `vfinal/PLAN.md` (30 Dec); `fop/RULINGS-FOP.md`; `v8/RULINGS-V8.md`; D-158.
226. The source list lacks sources this draft opened.
    - source not read; version 10; in the plan. Version 10 text lane. RFC 4231, only searched before, is now read as text (`fop/text/NOTES.md`).
    - Source: `sk-front-of-path/REPORT.md` (25 Dec).
227. EMV Books and 3-D Secure were not opened (click-through; the owner would download them).
    - source not read; version 10; **OPEN AND UNOWNED**. No later page.
    - Source: `sk-front-of-path/REPORT.md` (25 Dec).
228. Forks of the front of path text so far: a forged request counts against the request limit, and an entry method of 0 is malformed.
    - decision waiting on the owner; version 10; in the plan. The text lane, then the register.
    - Source: `fop/text/NOTES.md`, "Decided, with the reason" (30 Dec).

### Version 11: disputes

229. Disputes must be reworked against parts, interest and refunds, including where the credit date of a verdict goes on the statement (1026.7(b)(3)) and host checks.
    - text; version 11; in the plan. `PLAN.md` version 11.
    - Source: `rulings/RULINGS-LIST.md` 2.5 (28 Dec); `sk-disputes/REPORT.md`.
230. Pairs without rules: disputes with parts, disputes with interest, and one order on a closed day.
    - decision waiting on the owner; version 11; in the plan. `PLAN.md` version 11.
    - Source: `DECISIONS-FOR-REVIEW.md` "Open" 10.
231. The disputes draft had no second blind reader.
    - test gap; version 11; **OPEN AND UNOWNED**. No later page.
    - Source: `sk-disputes/REPORT.md`.

### Version 12: tokens and virtual cards

232. Token and virtual card questions.
    - decision waiting on the owner; version 12; in the plan. `PLAN.md` version 12.
    - Source: `rulings/RULINGS-LIST.md` 4.2; D-163 to D-167; `DECISIONS-FOR-REVIEW.md` "Open" 8.
233. The EMVCo tokenisation framework was not opened.
    - source not read; version 12; **OPEN AND UNOWNED**. No one is asked to get it.
    - Source: `DECISIONS-FOR-REVIEW.md` (D-163 to 167); `sk-tokens-vcn/REPORT.md`.
234. Feasibility and decode cost are unmeasured, one rule case cannot be expressed, and widened masks need a test; the draft had no inspector.
    - test gap; version 12; in the plan. `PLAN.md` version 12 and its quality bar.
    - Source: `sk-tokens-vcn/REPORT.md`.

### Version 13: kinds of authorization

235. Estimate against final authorization, two hold periods, the extending request and refund authorization.
    - text; version 13; in the plan. `PLAN.md` version 13. Draft report written at 13:09.
    - Source: `DECISIONS-FOR-REVIEW.md` set-aside list.
236. Twenty-three questions of the authorization kinds draft; 7, 8, 17, 10 and the day count of 3 are for a specialist first.
    - decision waiting on the owner; version 13; in the plan. Draft review, then the register (`PLAN.md` quality bar).
    - Source: `sk-auth-kinds/REPORT.md`, "Questions and recommendations" (30 Dec).
237. Not verified in that draft: how issuers answer odd extensions, the day count, no limit on extensions, no reader of `mcc`, invented rates; no build or model in the repository.
    - test gap; version 13; in the plan. Draft review and the rules text.
    - Source: `sk-auth-kinds/REPORT.md`, "Rested on and not verified".
238. What the draft asks of its neighbours: flags that a later version can widen, an advice of 0, three more refund states, and the clash with single-use virtual cards.
    - text; version 13; in the plan. `PLAN.md` step 2, the version map, and the later texts.
    - Source: `sk-auth-kinds/REPORT.md`, "Findings" and "What the neighbours must know".

### Version 14: credit balance and refunds taken back

239. Paying out a credit balance, and taking back a refund sent in error.
    - text; version 14; in the plan. `PLAN.md` version 14. Draft lane started, no report yet.
    - Source: `DECISIONS-FOR-REVIEW.md` set-aside list; `rulings/RULINGS-LIST.md` 2.6.

### Version 15: second rate

240. A second interest rate with payment allocation.
    - text; version 15; in the plan. `PLAN.md` version 15. Draft lane started, no report yet.
    - Source: `DECISIONS-FOR-REVIEW.md` set-aside list.

### Version 16: stand-in completed

241. A successor manifest, so the mid-year claim can be observed.
    - text; version 16; in the plan. `PLAN.md` version 16.
    - Source: `DECISIONS-FOR-REVIEW.md` set-aside list (D-046); `HANDOVER.md` table (header holds no rules version).
242. A separate answer record, so "issuer and network both answered" can be attacked.
    - text; version 16; in the plan. `PLAN.md` version 16.
    - Source: `DECISIONS-FOR-REVIEW.md` set-aside list (D-065).

### Version 17: limits by entry method and card slots

243. Limits by entry method, a card counter, and a slot per card number.
    - text; version 17; in the plan. `PLAN.md` version 17. Draft report written at 13:08.
    - Source: `DECISIONS-FOR-REVIEW.md` set-aside list.
244. Giving back what a virtual card had spent.
    - text; version 17; in the plan. `PLAN.md` does not name the give-back. The draft `sk-entry-limits/REPORT.md` asks about it (questions 9 and 10).
    - Source: `DECISIONS-FOR-REVIEW.md` set-aside list (D-164, D-166).
245. A true swap of card numbers cannot be shown without an engine change. The draft recommends not building it and saying so.
    - decision waiting on the owner; version 17; in the plan. Marked there as a decision for the owner. `PLAN.md` "Main risk" says such a case goes to him.
    - Source: `sk-entry-limits/REPORT.md`, "Engine change" (30 Dec).
246. Eleven questions of the entry limits draft; numbers 3 and 10 decide money and 4 and 5 have no source.
    - decision waiting on the owner; version 17; in the plan. Draft review, then the register.
    - Source: `sk-entry-limits/REPORT.md`, "Questions".
247. The draft needs two versions, not one, which adds a version to the planned line; other areas' texts must be corrected when it lands.
    - text; version 17; in the plan. `PLAN.md` step 2, the version map.
    - Source: `sk-entry-limits/REPORT.md`, "For the coordinator".
248. Not verified in that draft: how a chip counter and entry limits work in practice, a clearing from the wrong bank, giving back on real virtual cards; no model and no second reader.
    - test gap; version 17; in the plan. Draft review and the rules text.
    - Source: `sk-entry-limits/REPORT.md`, "Rested on and not verified".

### Version 18: statement completeness

249. Statement completeness under Regulation Z, and fee waiver and reversal.
    - text; version 18; in the plan. `PLAN.md` version 18. Draft lane `cc/sk-statement` started.
    - Source: `rulings/regulation-z-gaps.md`; `rules-cite-fixes/REPORT.md`.

### Version 19: chargebacks

250. The network's side of disputes (chargebacks).
    - text; version 19; in the plan. `PLAN.md` version 19. Draft lane `cc/sk-chargebacks` started.
    - Source: `PLAN.md`; `sk-disputes/REPORT.md`.

### No version: the wire edge

251. Wire mapping questions: how finely time and cents are written, which elements are mandatory, the presentment function code, the element for the amount left after a partial reversal, DE 37 in a 1240.
    - decision waiting on the owner; no version; in the plan. Register; `PLAN.md` "No version".
    - Source: `wire-edge/REPORT.md`, "Open"; `DECISIONS-FOR-REVIEW.md` "Open" 9.
252. Eight forks of the wire mapping, the last one new: refuse a wrong issuer or carry it.
    - decision waiting on the owner; no version; in the plan. Register.
    - Source: `wire-edge/REPORT.md`, "The forks, as they stand now".
253. Not verified: the ISO 20022 schemas, one file hash, and DE 11, 37 and 62 in a real 1240.
    - source not read; no version; in the plan. Fetch by hand, below. `PLAN.md` "No version".
    - Source: `wire-edge/REPORT.md`, "Not verified".
254. Five blocking and several smaller findings of the wire mapping.
    - text; no version; done later. Fix round `89c106a5` (`wire-edge/REPORT.md`, "Fix round"). One house-form point declined.
    - Source: `wire-edge/INSPECT.md`.
255. A message converter, and perhaps a live listener later.
    - text; no version; in the plan. `PLAN.md` "No version"; the listener is in `NEVER.md`.
    - Source: `DECISIONS-FOR-REVIEW.md` set-aside list (D-168 to D-170).

## The cold reader's list, item by item

`cold-reader/REPORT.md` (25 December). The register says nobody had checked it against later work.

| Cold reader item | Answered later? | Backlog items |
|---|---|---|
| 1 | No. | 79 |
| 2 | Partly: version 5 adds a second writing operator. No HLD wording. | 80 |
| 3 | Partly: the README (`readme-truth/PLAN.md` rows 22, 27). Not the HLD. B-072 was repaired on `main`; B-003 and B-088 are open. | 3, 9, 81 |
| 4 | Yes: `readme-truth/PLAN.md` section 1. | 82 |
| 5 | Yes: `readme-truth/RUNS.md`, `results-29-dec/RUNS.md`. | 83 |
| 6 | Yes: `readme-truth/PLAN.md` row 25, `RUNS.md`. | 84 |
| 7 | Yes: `readme-truth/PLAN.md` row 31. | 85 |
| 8 | Partly: a README line (row 24). The decision is not recorded. | 86 |
| 9 | No. | 87 |
| 10 | Partly: later versions add independent models. No `AGENTS.md` rule (`readme-truth/PLAN.md` row 34). | 88 |
| 11 | No. | 89 |
| 12 | No. | 90 |
| 13 | Yes: `rulings/RULINGS-LIST.md` 2.6, D-205. | 91 |
| 14 | Partly: the wording (D-204). Not the release check. | 92 |
| 15 | Partly: B-086 is fixed; B-090 is open; the sentence is not changed. | 10, 93 |
| 16 | No. | 94 |
| 17 | No. | 95 |
| 18 | No. | 96 |
| 19 | No. | 97 |
| 20 | No. | 98, 99, 100, 101, 102 |

## For a second machine

The work moves from this laptop (native Linux) to another PC (Linux under WSL). The "reference machine" in the pages is a WSL2 desktop with an i5-12600K.

### Set up first

| What | Why | Page |
|---|---|---|
| Copy `/home/julian/Projects/mc-tpr-2026-06-09.txt` by hand. It is outside every repository and is not to be committed. Text hash starts `2ee30b7d`. | Versions 7 and later and the wire mapping cite its line numbers. | `v7/RULINGS-V7.md`; `wire-edge/REPORT.md` |
| Carry the local branches and worktrees. Several were never pushed. | The pages name local branches. | `rulings/RULINGS-LIST.md` head |
| Install the GnuCOBOL compiler `cobc` (on the laptop through micromamba, `nc-tools`). | Without it the COBOL checks report unavailable. | `gate-29-dec/tools-check/README.md`; `AGENTS.md` |
| Set `NC_ZOO_DESKTOP=1` with a display (or Xvfb) for the window test. | It was unavailable otherwise. | `gate-29-dec/tools-check/README.md` |
| Expect no hardware graphics (Vulkan) under WSL. The GPU tests use the software adapter. | | `AGENTS.md`, Environment |
| Check that `unshare --user --map-root-user --mount` works. | The export mount test needs it. Nobody ran it there. | `fix-export/INSPECT-3.md` 3 |
| Move anything wanted from `/tmp` and scratch folders first. | A restart of WSL clears them. | general |

### Never run anywhere, or not at the current heads

| What to run | Note | Page |
|---|---|---|
| `rerun.sh` (the measurements) | `RESULTS.md` measurements are still at `92e99d8`. Laptop figures sit only in `target/readme-truth/RESULTS-laptop.md`. | `RULINGS-LIST.md` 6.6; `readme-truth/PLAN.md` 6 |
| The rest of the long tier, `barriers` long and `errors` long among it | Never run. | `RULINGS-LIST.md` 6.6; `readme-truth/RUNS.md` |
| The full packaging dry run | | `RULINGS-LIST.md` 6.6 |
| The long `nanocrick-dst` property suite | | `RULINGS-LIST.md` 6.6 |
| `cargo miri` | Never run. | `first-commit/FOR-INSPECTOR.md` |
| The ignored tests (long, release only, or run by hand). The version 3 join counted 17 in the card year. | The version 4 and 5 lanes did not run them. | `v4/TODO.md`; `v5/world/FOR-INSPECTOR.md`; `v3/join/INSPECT.md` |
| All attack suites over versions 4 and 5 | Only `oracle` and `invariants` were run for version 4. | `v4/TODO.md`; `v4/v3-merge/INSPECT.md` |
| Version 3 at scale `long`, and all 90 mutants (planted faults in the `mutants` suite) | 52 older mutants were run on 28 December; not all 90 together. | `v3/L5/FOR-INSPECTOR.md`; `readme-truth/RUNS.md` |
| `proof-core` and `proof-errors` for the version 6 and 7 texts | Queued, then withdrawn. | `v6/text/NOTES.md`; `v7/text/NOTES.md` |
| The year against the oracle at seeds 9001 and 9002 | One seed only. | `HANDOVER.md` |
| Three `proof-sim` tests of the power suite, if not seen in a later full run | | `fix-life/INSPECT.md` |

### Run only on the laptop, only small, or under load: run again

| What | Note | Page |
|---|---|---|
| All suites at `fast` and `release`, `mutants` included, and `kills`, `oracle`, `external` at `long` | Recorded on the laptop at `e95ce482` (28 December), load 4 to 10, on battery; a first mutants run was lost to suspend. | `readme-truth/RUNS.md` |
| 22 result rows at `2381b558`, fast and release | 29 December, load up to 18, battery. `mutants` and all long rows left out. | `results-29-dec/RUNS.md` |
| The mutants suite under cargo 1.99.1 and 1.100 | The repair was run on 1.99.1 only as one test target. 1.100 never. | `mutants-main/REPORT.md`; `RULINGS-LIST.md` 6.6 |
| The full card year leg and the other legs on cargo 1.99.1 | Not run. | `mutants-main/REPORT.md` |
| Leg timings | A card year leg takes about 15 minutes. | `vfinal/PLAN.md` |

### Timing sensitive

| What | Note | Page |
|---|---|---|
| The `fast` tier against its 5 minute limit | About 14 minutes on the laptop. Measure on the main PC alone. | `v3/L5/FOR-INSPECTOR.md`; `v3/RULINGS-V3.md` |
| `attack change`, the 25 new version 5 matrix cells, the 46 new version 7 streams | Not timed. | `v5/RULINGS-V5.md`; `v7/text/FOR-INSPECTOR.md` |
| `check_partitions` hashing on a whole year | Not measured. | `v5/TODO.md` |
| The push length check in January and the year | Not measured. | `fix-files/REPORT.md` |
| `proof-sim` | About 70 minutes under load on two cores. | `prop-first-commit` pages |
| `attack sim` under load (B-090), B-094, `without_a_world_flag_generate_and_run_make_the_default_world`, the crash and timing tests | Known to fail or wobble under load. Run one test job at a time. | `BREAKS.md`; `oracle-year/INSPECT.md`; `AGENTS.md` |

### Special to WSL or to hardware

| What | Note | Page |
|---|---|---|
| Keep target and run folders on the Linux file system, not `/mnt/c` | `/mnt/c` is 9p; no promise holds there after power loss. | `prop-first-commit/REPORT.md`; `AGENTS.md` |
| Clock steps backwards (B-096, B-017) | Seen on the reference machine. The repair was tested with file dates only. | `mutants-clean/INSPECT.md` |
| B-051 reproduction at `1d54da5` | Not checked. | `mutants-clean/INSPECT.md` |
| A real power cut or a failed sync on a real device | Never done on any machine. | `first-commit/INSPECT.md` |
| Other file systems, processors, memory allocators | Not covered (only ext4 with WSL2 and native Linux, Intel). | proof design 13.2, row R9 |

## To fetch by hand

Addresses are given only where a page gives one.

| Document | Address | What waits on it | Page |
|---|---|---|---|
| Schemas `cain.001.001.05` to `cain.006.001.05` (`.xsd`); the first three matter most | https://www.iso20022.org/iso-20022-message-definitions (HTTP 403 to a script) | The wire mapping's element names and rows. Compare SHA-256 with its section 11. Keep outside every repository. | `wire-edge/REPORT.md`, "Files to fetch by hand" |
| Schemas `cain.027.001.04` and `cain.028.001.04` | same page | Chargebacks (versions 11 and 19) | same |
| Message definition report of the ATICA set | same page | Mandatory elements, minor units, response codes | same |
| External code sets file (`ExternalMessageFunction1Code`) | same page | The function code of a presentment | same |
| Current Mastercard Chargeback Guide | No current address. `mastercard.us` served the 13 December 2018 edition; the `.com` path failed. | Disputes and chargebacks (11, 19); authorization kinds (13); entry limits (17) | `cite-other/REPORT.md`; `sk-refunds/REVIEW.md` 8; `sk-auth-kinds/REPORT.md`; `sk-entry-limits/REPORT.md` |
| Visa Core Rules | No document link on the public page | Other-network claims | `cite-other/REPORT.md` |
| Registered copy of the court order | CourtListener, 403 | Nothing now: later pages opened the orders (`rules-cite-port/INSPECT.md`) | `cite-other/REPORT.md` |
| Texts of ISO 18245, the ISO 20022 message definition report, EMVCo specifications | No address on the page (listings only) | The rules source list | `cite-other/REPORT.md` |
| ISO 8583 text | No address (member or paid) | Wire mapping | `sk-wire-edge/REPORT.md`; `wire-edge/REPORT.md` |
| EMVCo payment tokenisation framework | https://www.emvco.com/?p=10888 | Tokens (version 12) | `sk-entry-limits/REPORT.md`; register D-163 to D-167 |
| EMV Books 1 to 4 | https://www.emvco.com/document-search/ (click-through) | The card counter (17); front of the path (10) | `sk-entry-limits/REPORT.md`; `sk-front-of-path/REPORT.md` |
| EMV 3-D Secure | No address on the page (click-through; the owner would download it) | Front of the path (version 10) | `sk-front-of-path/REPORT.md` |
| The network's authorization and clearing message specifications, and Form 041f | No address on the page | Entry limits and stand-in limits (17) | `sk-entry-limits/REPORT.md` |
| Check that the Visa rules of April 2024 are still the current edition | `bo.review.visa.com` | Stand-in (version 6) | `sk-stand-in` pages |
| ISO pages (`iso.org`, `iso20022.org`) and the Mastercard rules pages | 403 to a script | Source list rows HR-10 and HR-11 (the Mastercard manual text is now saved by hand) | `rules-cite-port/NOTES.md` |

## Pages not read, or not finished

- The sweep read inspection, review and report pages by their sections on open, unchecked and handed-on points, not every page whole. Long tables of changed lines were skimmed.
- The register (`DECISIONS-FOR-REVIEW.md`) was read at its head, its last part and single entries. D-001 to D-218 were not read one by one, so its open questions are only here as far as its last part and the other pages name them.
- `rulings/regulation-z-gaps.md` and `rulings/decision-drafts.md` were read in part.
- `vfinal/TEXT-INSPECT-BRIEF.md` was not read.
- `v3/L5/INSPECT.md` was still being written: its non-blocking section was empty.
- Of the draft lanes for versions 13 to 19, the reports for 13 and 17 arrived during the sweep and are in. Those for 14, 15, 16, 18 and 19 had not arrived. Add their open points when they do.
- The interest text lane had no pages under `out/`. The front of path lane wrote its first notes during the sweep.
- Another sweep of the design tree made its own backlog (notes commit `9f23afc5`). It was not read or merged with this one.
- Notes, logs, scripts, models and evidence folders were mostly not opened.
- The old provisional texts' inspections (`out/sk-*`) and their model disagreement pages were not traced point by point to the rebuilt texts.
- Branch checks were spot checks on a few lines, not a comparison of every marker.
