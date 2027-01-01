# At the cut: where each piece stopped on the laptop, 1 January 2027

The last page written on the laptop. It says, for each piece of work, the branch and head on GitHub, what is proved and by whom, and the first thing a successor does. Heads were read from `git ls-remote` at the time given at the end. `out/handoff/BRANCHES.md` has every branch.

Every agent of the laptop session is stopped. Nothing of theirs runs anywhere. A log that ends in the middle is a run that was cut, not a failure.

## 1. Version 4 (the expiry of a hold): finished

| | |
|---|---|
| Head | `791b015f`, on `cc/v4-close`, `cc/v4`, `cc/card-year` and `main` (all four fast-forwarded and pushed at 08:53; `main` came from `743265c3`, `cc/card-year` from `84593f62`) |
| Gate | All nine legs green on `0aee7e50` (`out/v4/step4/gate-0aee7e50/summary.txt`). `791b015f` changes two text files after it; legs 7 to 9 were run again on it: green: card year 3,221 passed, 0 failed, 20 ignored; release settlement 203; ants 63; petri 103; no suspend in the run (`out/v4/whole/gate-791b015f/summary.txt`) |
| Inspection of the whole difference | MERGE after two corrections to text, both made in `791b015f` (`out/v4/whole/INSPECT.md`). No fault found in the rule, pipeline, oracle, checker or world; five hand-worked cases matched both programs at 158 savepoints; every version 4 digest of README and RESULTS reproduced |

**Owed:**

1. **27 of the inspector's 28 plants never ran** (the lock was not free in time). They are built by `out/v4/whole/scripts/plants.py`; `INSPECT.md` has the steps. Until they run, "the tests catch defects" rests on the per-area inspections (`out/v4/*/INSPECT.md`), not on the whole-difference one.
2. Nothing at the scale `long`; the whole list of 114 mutants on the final code (`out/handoff/RETEST.md` section 3, rows 1 to 8).
3. For Julian: `docs/intent/core/runtime/runtime-design.md:370` is no longer quite true at version 4 (finding 3 of the inspection), and the three proposed texts of `out/v4/step4/PROPOSED-PROJECT-PAGES.md`.

## 2. Version 5 (a rule that comes into force in mid-year): four pieces open

`cc/v5` is at `e09a6038`, the third merge, fast-forwarded at 08:55 on the author's leg and not on an inspection.

| Piece | Branch, head | State |
|---|---|---|
| Checker and comparison joined; second merge of version 4 | `cc/v5-m2` `0076ca87` | Inspected, MERGE (`out/v5/m2/INSPECT.md`); the inspector ran the whole leg: 3,651 passed, 0 failed, 19 ignored; settle 208 |
| Third merge of version 4 (its closing step and `791b015f`) | `cc/v5-m3` `e09a6038` | **Not inspected.** Author's leg at `1ba7e81d`: 3,651 passed, 0 failed, 20 ignored; settle 208. `e09a6038` adds two text files; `proof-matrix` on it, run by the coordinator: 120 passed, 0 failed (`out/v5/m3/logs/matrix2.log`). Page: `out/v5/m3/FOR-INSPECTOR.md` |
| Suites lane (matrix, kills, determinism, 39 mutants) | `cc/v5-suites` `263e4d77` | **Not finished, not inspected.** 14 of 16 lines closed, each with a plant seen red (53 of 53); PROOF-1312 and 1313 stay open until the mutants run. `kills`, `matrix`, `determinism` passed at `fast` and `release` before the floors were raised. The 39 mutants are built once and none has run. No whole leg. `out/v5/P5c/STATE.md` |
| `attack change` lane | `cc/v5-change` `64b8be45` | **Not finished, not inspected.** 27 lines closed with a plant seen red; 30 open, all with tests, their plants unrun. `attack change --scale fast`: 113 cases, 10 of 10 planned kills landed, 4 s. One corrected test compiles and was never run (`c5651dd1`). `out/v5/P5d/STATE.md` |

Both lanes start from `0076ca87`, not from the third merge.

**A successor does, in this order:**

1. An inspection of `cc/v5-m3` by an agent with no context (brief: as for `cc/v5-m2`, see section 4 of this page for where the briefs are). Small: two merges, the silent joins the author names.
2. Finish the suites lane from its `STATE.md` (first: run the 39 mutants, built once and never run), then its page `FOR-INSPECTOR.md`, then an inspection.
3. Finish the `attack change` lane from its `STATE.md` (first: run `plants.py`, then the suite at `release`), write its `FOR-INSPECTOR.md`, then an inspection. To tell the inspector: the suite's code was drafted before its tests were seen red; N3 keeps the run tag, which departs from SWITCH-032; `README.md` was put back and `readme.patch` is applied after the merge with `cc/v5-m3`.
4. Join the two lanes and `cc/v5-m3` (shared files: `scale.rs`, `README.md`, `proof-specs.md`; if both lanes took break B-112, the later one is renumbered; PROOF-688 to 691 are the suites lane's, 692 to 695 the other's, 696 to 699 the closing's).
5. Closing C5 of `out/v5/P5.md`: README, RESULTS, the whole mutant list (153), the gate, one inspection of the whole difference. Then `cc/card-year` and `main`.

**Small findings not yet done** (from `out/v5/m2/INSPECT.md`, for the closing): PROOF-687 is tested only with an absent `epochs.tsv`, not with a file holding a life that did not commit the epoch (the program is right); no test holds the "up to 8" of PROOF-686; `a_run_of_version_5_checks_the_epoch_it_restored` should cite PROOF-687; the README names the line `version` for `check --epoch` only, not for `run`.

## 3. The joined texts, `cc/line`

| | |
|---|---|
| Head | `6a00c67e` |
| On it | versions 6 to 18 in the order of `HANDOVER.md` section 3 (16 steps) |
| Read by a fresh reader | everything up to `215c190d`. `6a00c67e` (a misplaced exception of step 16 repaired, two tables) is read by nobody; its Rust document run was not made |
| Left | corrections of call 42; then steps 19, 22, 23, 24; then the last join |

**The line needs corrections before step 19, and before anything of version 14 or 15 is built.** The reader of steps 16 and 18 (`out/vfinal/join/steps/16-18-READER.md`) found nine things; the part of the corrections that deals with a payment coming back to a disputed account is "not ready to build". Call 42 in `out/vfinal/CALLS-IN-MESSAGES.md` rules on every one of them and on the reader's four questions. **None of call 42 is carried out.** The reader's scripts and its patch of model A are in `out/vfinal/join/steps/checks/reader-16-18/`; model B is not patched.

A successor starts from `out/vfinal/join/STATE.md` (the method, every command, the traps, the open questions for the last join), carries out call 42 on both models as one commit, has a fresh reader read that commit and `6a00c67e`, and only then goes on to step 19.

Not judged by any check, and named so: runs with another late fee; 10 of 3,000 drawn runs with another answer to a take-back or a claim; `joined_misread.py A` beyond 117 at the new head.

## 4. Where the briefs are

A successor that dispatches an inspector or a reader can copy what worked: the text briefs `out/vfinal/TEXT-BRIEF.md` and `TEXT-INSPECT-BRIEF.md`; for code, "For every lane" in `out/v4/L4.md` and `out/v5/P5.md`. The inspectors' own pages show what they were asked in their first lines and section headings (`out/v5/m2/INSPECT.md`, `out/v4/whole/INSPECT.md`). What every inspector was told: start with no context; your own clone; your own plants beside the author's; run what you can yourself and say plainly what you did not verify; change nothing.

## 5. The register

`out/DECISIONS-FOR-REVIEW.md` holds D-001 to D-971. Its sixth issue is the laptop's last and closes at 08:41; calls 41 and 42 are in it. It says that `main`, `cc/card-year` and `cc/v4` had not moved and that legs 7 to 9 were still running: both were settled at 08:53 as section 1 says, and `cc/v5` moved at 08:55.

## 6. What was done in the last three hours, and is therefore young

Julian asked at about 06:45 for three hours of preparation, and at about 07:15 for twice the agents and for pushing and merging without holding back. So, honestly:

- `cc/v4` and `cc/v5` were fast-forwarded before their inspections had ended (both inspections then said MERGE).
- The suites lane and the `attack change` lane were started from `cc/v5-m2` while it was still under inspection, and were cut at a deadline, not at an end.
- The third merge, the reader of steps 16 and 18, the retest page and the rules draft were each written in about an hour by agents that knew they had an hour.
- The two text corrections of version 4 were made by the coordinator itself and not by an author agent.

## 7. Left on the laptop

Seventy-odd worktrees under `/home/julian/Projects`, all clean and all pushed (`BRANCHES.md`); their `target/` directories deleted. The scratch directory under `/tmp` is not kept. The rule documents are in the laptop's `~/Documents` and `~/Projects/mc-docs`; they go to the main PC by Julian's hand, outside the repository.

Heads read from `git ls-remote` at 08:56 EST.
