# Inspection of lane P5d: `cc/v5-change`, head `78a4db83`

**Verdict: MERGE AFTER CORRECTIONS.** VERDICT-TEXT

Inspected in clones of my own under `~/projects/cy-scratch/insp-change.yEgI/` (`repoC` clean, `repoB` and `repo` with my plants, `repoM` the trial join). Nothing in `~/projects/nanocrick-v5-change` was touched, nothing committed, nothing pushed. Scripts and logs: `inspect/`.

## Findings, by weight

FINDINGS

## 1. The 57 lines, clause by clause

How to read it: **held** means a test that cites the line fails when the clause is broken (by a plant of mine, by the author's, or plainly by what it asserts). **Not held** means the program does it, as far as I read or ran, and no test would notice if it stopped. F-numbers are wrong facts I gave the judge (§2), names in capitals are plants (§3).

| Line | Tests that cite it | Result |
|---|---|---|
| SWITCH-036 | `the_complete_comparison_over_z_passes` | "exactly one result", "failed whatever is missing", "incomplete otherwise": held, by `outcome()` and by every case of `requires` (a failed case with things missing stays failed: F31). "With the number of each such line": **not held**: with the numbers taken out of the report and out of the text of the incomplete result (NO-LINE-NUMBERS) every test is green. The tests take the numbers from the judge's findings, not from what is printed. "A case the streams do not contain and a run not made are both not met": held (`a_run_that_was_not_made…`, `a_case_whose_records_are_left_out…`, F16, F42). |
| SWITCH-042 | `the_suite_passes_and_its_report_…` | Run parameters with `DAYS`, stream SHA-256, each `E` tried, executable and arguments of each life: held. The SHA-256 of tables, last table, egress and dead letters: the test asks only that lines with these words are there; with the digests of egress and of the dead letters changed over (REPORT-SWAPS-SINKS) every test is green, so **no digest in the report is held**. The fields of a life's record in the report (version, restore, table, first, records): **not held** (REPORT-NO-RULES leaves them out; green). |
| SWITCH-049 | the same | The three sentences are in the report: held. They are constants (`report.rs`, `LIMITS_OF_IT`) and are printed whatever the runs were; the first, "only at barriers before the first record of kind 6", is true because `plan()` offers no other barrier and SWITCH-028 fails a stop elsewhere (F33; no test holds that: STOP-NOT-OFFERED is green). |
| SWITCH-050 | `a_year_with_a_history_beside_z_…`, `the_suite_passes…` | "Only when passed": held. "`DAYS >= 365`": held (Y1 and Z alone do not claim it). "A changed run whose `E` is in July": not separately held. The test takes away the changed runs where the cases stand and keeps the one of 20 July; the result is *incomplete* (SWITCH-048) and so no year is claimed. It cannot show that `shows_a_year` looks at July itself. No comparison over a year can pass without a change in July (SWITCH-025), so nothing false can be printed. |
| SWITCH-012 | **none cites it** | The judge holds N1 to N5 to a table at each barrier, and a test asks for it (the last case of `the_throughout_run_is_judged_as_y17_states`; N-NEEDS-NO-TABLES is red there, with "a table that was not compared"). That test has no `@spec` for this line. The judge does not hold the oracle, T0 and the changed runs to it: **finding 3**. |
| SWITCH-013 | `the_complete_comparison…`, `the_throughout_run_is_judged…`, `a_limit_rule_that_is_wrong…` | "Differs from the oracle in a byte" of a table, the last table, egress, dead letters: held, four edits, each asked for the line. "Anything but one life": held for two lives (and T0-RESTARTED, §3). "With version 5, began at 0 with an empty table, read the stream to its end": **not held**; one life of version 4, or one that began elsewhere or read less, is asked for by no test (T0-ONE-LIFE-ONLY is green). The judge itself is right: F10, F10b, F10c. |
| SWITCH-044 | `the_complete_comparison…`, `the_throughout_run_is_judged…` | Without an oracle the result is incomplete with this line: held. That the suite gives the judge the oracle's bytes and not others: **not held: finding 2** (ORACLE-IS-T0 is green). |
| SWITCH-040 | `a_change_that_loses_something_of_the_old_state_fails` | Held, with real runs that lose a field each. The union of the two runs' barriers is compared, so a table that one run lacks is a difference (F1c, F1d; no test has that case, MISSING-TABLE-IS-EQUAL is green: finding 3). |
| SWITCH-041 | `who_ran_which_version_is_judged…` | "Last table the run had committed, byte for byte", "empty table when none", "first record applied is the one after the CHECKPOINT": held (IMAGE-GONE, F10, F31). The exception for N2 and N3 "in the bytes that -031 and -032 change": the harness compares a table changed by the same function that made the change, so the exception is as wide as that function; for N3 the digests of Y14 bound it (N3-KEEPS-WORLD is red there). |
| SWITCH-018 | `a_life_writes_down_what_it_applied…`, `a_kill_is_what_its_evidence_shows`, `every_life_is_a_process…` | Executable SHA-256, arguments, restore (epoch, position, or "did not end"), table SHA-256, first record, how it ended: held. **"The version is read from the rules the life applied and not from the request": not held.** No test has a life whose request and rules differ; the line `rules` is written from the constants settlement was built with, and PROOF-1304 names "the operators and settlement". "The number of records it read": a killed life has no line `records`, only `reached`; the design's table says so, the line does not. |
| SWITCH-045 | `a_life_writes_down_its_phase_…`, `a_kill_is_what_its_evidence_shows` | Signal as the parent saw it, phase, named epoch: held. "The position it had reached": for a kill after a commit the test compares a prefix of the line only; **not held**: a life that says one position more than it reached (REACHED-ONE-MORE) is green everywhere. |
| SWITCH-046 | `a_kill_is_what_its_evidence_shows` | Record missing, record changed after the end, killed without evidence, evidence without "killed", another phase, restore that does not fit: each asked for with its line; F43. "Changed after the life ended" is found by hashing the record again: **not held** in the suite: without the second look (NEVER-LOOKS-AGAIN) everything is green. What the judge answers to a changed record is held. |
| SWITCH-047 | `the_throughout_run_is_judged…` | "Started each life itself" and "over a run that held nothing": held in the judge, by facts set to false. That the maker sets them truly: `started` is the constant `true`; `fresh` is computed in `runs.rs`, and no test gives the maker a directory that holds something: ALWAYS-FRESH is green. |
| SWITCH-028 | `who_ran_which_version…` | Lives 4 then 5, first at position 0, stop at an offered barrier, resume from `E`: held (THIRD-LIFE-IS-4, STOPS-LATE, F33). "Which together applied at least one record": I did not find a case for it; not verified. "Offered" is held by the judge (F33) and by no test (STOP-NOT-OFFERED is green). |
| SWITCH-029 | `who_ran_which_version…` | First part of N4 dead-letters the first `LIMIT_SET` with reason 11 at operator 0: held in the judge; in the maker it is read from N4's dead letters, and it works (with STARTS-5-SAYS-4 the suite fails N4 by this line), but no test would notice a maker that always says yes (LIMIT-DEAD-ALWAYS is green). Another executable, other arguments: held (F41a to d); N2 and N3 excepted as the line says (F9, F9b). No test holds `--check-invariants`, `--keep-images` and `--pause-at` among the arguments (ARGS-LOOSE is green); the judge does (F41a, F41d). |
| SWITCH-030 to -034 | `a_run_that_must_differ_is_the_one_its_line_describes…`, `killed_changes_have_the_digests…` | N1 to N5 are made as the lines say and have the digests of Y14: held. N3's table: §4; N3-KEEPS-WORLD (the whole WORLD slot kept, not 8 bytes) is red in the digests. |
| SWITCH-035 | `a_run_that_was_not_made…`, `a_run_that_must_differ…` | "Not the run its line describes": held. N1, N2, N4, N5 approve a request T0 refuses at the limit; N3 refuses with code 3 one that T0 approves after `E`: held (STARTS-5-SAYS-4, F38). "A difference in the dead letters alone is not enough": held by how the judge decides, from response codes alone. The judge never compares a run N with T0 byte for byte (F39): a run with T0's bytes and a list of other response codes passes. The maker takes the codes from egress, so only forged facts get there. |
| SWITCH-017 | `a_run_that_was_not_made…` | Held: each N taken away is missed with this line. |
| SWITCH-025 | `a_run_that_was_not_made…`, `a_year_with_a_history…` | Every offered barrier for `DAYS <= 92`: held. First, last and one in July for a longer stream: **not held**: LONG-NEEDS-NO-FIRST is green. No test takes the first or the last changed run of a long stream away, and the year test keeps a barrier in July. The judge is right (F34). |
| SWITCH-026 | `a_run_that_was_not_made…` | Three kills must be there: held for "there" (each taken away is missed). "Before it read the CHECKPOINT `E`", "the next restore ended at an earlier barrier": **not held**: KILL-026-ANYWHERE is green. **"The first life with `R = 5`"**: the judge takes any life with version 5 (F3 passed). In the runs the suite makes it is the first. |
| SWITCH-027 | `a_run_that_was_not_made…` | T3 taken away or stale is missed: held. "At least twice": **not held**: T3-ONCE is green; the judge is right (F44). |
| SWITCH-014, -021 | `a_run_that_was_not_made…`, `a_case_whose_records_are_left_out…`, `z_has_each_case…` | Held: Z has the case where the page says (epoch 54), and without its records the line is missed (F8). |
| SWITCH-015, -016, -019, -020, -022, -023, -024, -051, -052 | `a_case_whose_records_are_left_out…`, `z_has_each_case_at_the_epochs_that_the_example_names` | Held, each at the epochs of Y16's table, and each missed when its records are left out. I read `facts.rs` against the nine lines and found them meant as written. |
| SWITCH-048 | the two `year::` tests | Held: a long stream without its own cases, and one whose first request follows July, are incomplete with this line. |
| SWITCH-007 | `killed_changes_have_the_digests_of_the_page…` | Held: four kills, two in each part, each with the digests of the page at every barrier after the resumption. ROW-007 |
| PROOF-692 | `a_kill_run_takes_no_unchecked_change` | Held for `--kill-seed` and `--kill-at`, exit 64, files unchanged. |
| PROOF-693 | `a_kill_is_what_its_evidence_shows`, `a_planned_kill_that_does_not_land…` | Held, with two real runs that miss (a kill past the end of the restore, a kill behind the barrier the life stops at) and by facts. ROW-693 |
| PROOF-694 | `a_raw_life_has_no_record` | Exit 64: held. "Before it touches a file": **not held** for the record file: RAW-RECORD-TOUCHES creates it before it refuses and is green. The test reads a missing record and an empty one alike, and compares only the run's directory. |
| PROOF-1298, -1299 | `every_life_is_a_process…`, `the_suite_passes…` | Held: the SHA-256 of the program, `--unchecked-change`, `--life-record`, equal arguments but for the four things named. |
| PROOF-1300, -1301, -1302 | `the_runs_over_y1_and_z_are_those_of_the_table…`, `the_runs_over_limits_change_at_three_barriers_and_at_long_at_every_one` | Held for the plan. PROOF-1302 was never run by the author; I ran it: §5. |
| PROOF-1303 | `a_life_of_the_version_before_has_three_operators…` | Held, and the test counts threads too early: finding 1. |
| PROOF-1304 | three tests in `proof-change.rs` | "Before a planned kill takes effect": held (ROW-1304). "The version from the `R` of the constants the operators and settlement were built with": as SWITCH-018, settlement's only. A life that finds its stop reached already writes **no** record, and the test pins the empty file; neither line says so. The suite makes no such life. |
| PROOF-1305 | `the_complete_comparison…`, `the_suite_passes…` | Held. |
| PROOF-1306 | `one_case_runs_alone_and_an_unknown_one_is_refused` | Exit 0 for passed: held (and run by me three times). Exit 1 and 2: the test holds the result and the findings of the report, not the exit code of a process. Read: `attack_cmd.rs:198` to `208` turns an incomplete report into 2 and failed cases into 1. The numbers in the printed text: as SWITCH-036. |
| PROOF-1307 | `a_year_with_a_history…`, `the_suite_passes…` | Held as far as SWITCH-042, -049, -050 are. |
| PROOF-1308 | `a_kill_is_what_its_evidence_shows`, `a_changed_run_whose_first_part_leaves_a_byte_of_version_5…` | Held for a changed run of one kind. "A changed run" of every kind: **not held**: INVARIANTS-T1-ONLY (nothing is looked for in the killed changes and in T3) is green. |
| PROOF-1309 | eight tests in `judge.rs` | Each row of Y17 has a case. Rows 10 and 17 are not tied to the words of the page as the others are (`requires` looks the row up in the example; these two cases do not), and row 17's "or failed" is tested as incomplete only. |
| PROOF-1310 | `the_two_forgeries_pass` | Held. My plant LIE is the second forgery done by the program: the suite says *passed*, as the line and the report's third sentence say. |
| PROOF-1311 | `run_and_life_answer_each_request_of_the_example_y15…` | All 12 rows of Y15 have a case (14 cases). Row 6 as the page writes it is refused earlier, with `CARD-E-STREAM-END` (65); the test adds a stream that ends twice to get the answer of the row (commit `e527bbb7`). The expectation was moved to what the program does, and that is the answer of SWITCH-010, so I count it right; the page's row would be clearer with that stream named. |
| PROOF-1316 | `a_life_with_a_record_is_not_held_to_the_numbers_of_the_whole…` | Held. |
| PROOF-1317 | `a_kill_is_what_its_evidence_shows` | Held; IMAGE-GONE shows it at work in real runs (exit 65 of a second part is *failed*). |

## 2. The judge

I gave `judge()` wrong facts of my own: the complete comparison over Z that the lane's tests use, with one thing changed each time (`inspect/inspect.rs`, log `inspect/facts.log`, 2 tests passed, each case prints the answer).

**It said *passed* for these wrong comparisons:**

| | What I changed | Why it passes |
|---|---|---|
| F1, F1b | the table of epoch 20, or of every barrier, taken from the oracle, T0 and every run that must be equal | only N1 to N5 are held to the number of barriers; the others are compared over the barriers that either of two runs has |
| F3 | the second, not the first, life with version 5 is the one killed in the restore of `E` | SWITCH-026 is met by any life with version 5 |
| F19 | a first part says it stopped at 20, and its last phase is a commit of 20 that never closed | the phase of a life that was not killed is not looked at |
| F45 | the second part of T1-20 says it read no record | the number of records is held for T0 alone |
| F39 | N1 has the bytes of T0, and its own list of response codes | SWITCH-035 is judged from the codes; no N is compared with T0 |
| F9, F9b | a life of N2 or N3 from another executable, or with another batch size | the line excepts N2 and N3, and says so |

None of these can come from the runs the suite makes today: the maker keeps every image, takes the codes from egress and plans the kill in the first life. They are places where the judge is looser than its line and leans on the maker.

**It answered rightly** (failed or incomplete, with the line I expected) for: a table gone from one run alone (F1c, F1d: SWITCH-040, -013); T0 from a table that was not empty, one record short, or with version 4 (F10, F10b, F10c); a life that began one barrier early (F31); a resumed life without its records (F8: -014, -021); a changed run that stops where nothing is offered (F33); a long stream without its barrier (F34); N3 that refuses nothing (F38); an argument more, another plan, another tail, no `--keep-images` (F41a to d: -029 each); no T0 (F42); a signal 9 nobody planned (F43); T3 that changes once (F44); no stream (F16).

**The five runs that must differ.** Each is made as its line says (read: `runs.rs`, `plan()` and `Maker`; run: the digests of Y14 in `killed_changes_have_the_digests…`, green). N3: §4.

## 3. My plants

PLANTS

## 4. SWITCH-032 (the emptied table of N3 keeps its run tag)

- **The reason is true of the program.** `start` refuses an image whose tag is 0: `src/run/images.rs:159` gives `Refusal::Untagged`, which becomes `CARD-E-IMAGE-UNTAGGED`. Every accepted TICK writes the tag: `src/settle/settlement.rs:70` (a TICK that is not effective) and `:166` (the end of a settlement step). No operator and no settlement code reads `WORLD.run_tag`; only the start check does (read: `grep run_tag src/ops src/settle`).
- **The wording is exact.** WORLD is slot 0 and `run_tag` is the `u64` at byte 0 (`src/wire/layout.rs:405`). `blank` in `runs.rs` keeps bytes 0 to 7 of the table and zeroes the rest.
- **The result is what the program gives, and what a table of zero bytes gives.** The lane's test requires `3ea43dc5…` at epoch 61 of N3, with the first difference at epoch 39, code 3 and 3 egress records; it is green in my runs (`inspect/times.log`, `inspect/plant-none.log`). I also let the independent oracle begin with a table of zero bytes at the record after the CHECKPOINT of epoch 38 (`inspect/inspect.rs`, `n3_from_a_table_of_zero_bytes_by_the_oracle`, in `inspect/facts.log`): it leaves `3ea43dc5…` at epoch 61 as well, and its table has the tag again. The test puts the page's tag into bytes 0 to 7 before it hashes, so the digest cannot show which tag a table had; that is so for every digest of the page.
- **One text was left behind.** `mid-year-rule-examples.md:991` (Y14, row N3) still says "version 5 with a table of zero bytes". The line, §10.1 and §12 of the design say "but for `WORLD.run_tag`".

## 5. The author's claims

| Claim | From the logs | Mine |
|---|---|---|
| Leg: 3,680 passed, 0 failed, 19 ignored, 964 s | `main-pc/turn.txt`: head `78a4db83`, dirty 0, `back 0` before and after, 963.91 s. `leg.log` sums to these numbers. That a `cargo clean` came before cannot be read from the log: it begins with `Finished … in 0.04s`, since the build was a step of its own | not repeated |
| Release `settle` 208 | `turn.txt`: head `78a4db83`, dirty 0, 208 passed | not repeated |
| Suite at `fast`: 113 cases, 10 of 10 kills, 25 s | **The log names no head** (`turn.txt`: `head` is empty; the run was started in a scratch directory). Counts as claimed | `inspect/suite-fast.log`: head `78a4db83`, clean, release build of my clone, machine alone, `back 0`: passed, 113 cases, 10 of 10 landed, exit 0, 27.6 s. Equal to the author's log but for the lines of the lives |
| Suite at `release`: 127 cases, 15 of 15 kills | the same: no head in `turn.txt` for either run | `inspect/suite-release.log`: passed, 127 cases, 15 of 15 landed, "the claim is shown for a year", exit 0, 76.4 s (load 21). Equal to `suite-release-final.log` but for the lines of the lives |
| Scale `long` | never run ("only its plan is tested") | `inspect/suite-long.log`: **passed, 338 cases, 15 of 15 landed**, a changed run at each of the 214 offered barriers of `limits`, every one equal to T0 in all 367 tables and both outputs, "the claim is shown for a year", exit 0, 882 s with the machine alone, `back 0`. The source tree of that clone held my inert plants by then (4 files); the release program was the one built from the clean head (SHA-256 `73670083…`, the same as in the two runs above) |
| No earlier test gone | `names.py ../m2/logs/leg2.log main-pc/leg.log`, run by me: 0 gone, 29 new, all in `proof-change`, no other result | |
| Plants all red | `plants.log`, `plants2.log`: every row FAILED, every named test green without a plant; I read the messages and each is about the planted thing. `turn.txt` gives `64b8be45 dirty 14` for `plants2`, where the page says "code and tests of `c7962405`": the log cannot show which tests were in the clone | not repeated; my own are in §3 |

**19 ignored, where `cc/v5-suites` has 20.** The 19 are those of the base (`0076ca87`: 3,651 passed, 19 ignored); this lane adds 29 tests and none is ignored. The sibling lane added one ignored test of its own, the run of its 39 mutants (`mutants::the_mutants_of_rules_version_5_are_killed`; `P5c/FOR-INSPECTOR.md`: "20 new (19 that run, 1 ignored)"). After the join the leg has 20.

The clock: `~/projects/clock.log` had 289 lines when I began, all `back 0`; every run of mine that counts notes the line before and after.

## 6. The cost of `proof-change`

The program starts about 900 processes of a debug build. The comparison over Z (133 processes) is made **four times**: once for the tests in `judged::` (shared there), once by the suite, and once in each of the two tests of `year.rs`, which call `complete(&maker, Z)` again although they change nothing in it.

Times with the machine alone, each test timed (`--report-time`). Other agents were compiling, and the load differs a lot between runs:

| Run | Whole program | The two `year::` tests | Load before, after |
|---|---|---|---|
| clean head (`inspect/times.log`) | 158.8 s | 121.9 s, 114.9 s | 24, 40 |
| trial (`inspect/times-trial.log`, `inspect/trial.diff`) | **53.1 s** | 42.3 s, 34.2 s | 24, 29 |
| clean head again (`inspect/times-again.log`) | 75.5 s | 50.4 s, 56.9 s | 19, 27 |

**Proposal, cheapest first; none loses an assertion.**
1. `year.rs`, `beside_z`: take `judged::world().whole.streams[0].clone()` in place of `complete(&maker, &made(d, "Z", …))`. One line and two `pub`. 266 processes fewer, about 30% of the program; in my trial 53 s against 75 s for the clean head beside it. On the author's 123 s that is about 85 s.
2. If more is wanted: `killed_changes_have_the_digests…` and `a_change_that_loses_something…` make their runs one after another; `run_cases`, which `complete` uses already, would make them side by side. They were the two longest tests in the trial (43 s, 52 s).
3. Not needed then: a smaller year. The year tests must have 365 days and a July, and cost 34 to 42 s once Z is shared.

The same program took 159 s and 75 s twenty minutes apart, so the author's 123 s is inside the spread of the machine, and "over the limit" is not a firm fact either way. Step 1 puts it under the limit in every run I saw.

## 7. What the join must know

Tried in `repoM`; nothing of it left the clone.

| Merge | Result |
|---|---|
| `f316ee4d` (suites) into `78a4db83` | clean. Auto-merged: `proof-design.md`, `proof-specs.md`, `parent.rs`, `scale.rs` |
| `e09a6038` (m3) into `78a4db83` | clean. Auto-merged: `proof-design.md`, `proof-specs.md` |
| m3, then suites | **conflict in `gym/card-year/tests/proof-evidence/mutants.rs`** (m3's comment "The rows of the four tables" against the suites lane's table `LIMIT_MUTANTS`). Not this lane's file. I took the suites side to go on |
| …, then change | clean. Auto-merged: `proof-design.md`, `proof-specs.md`, `parent.rs`, `scale.rs` |

After the three-way join:
- **It builds, and what I ran is green** (`inspect/join-tests.log`): the library tests of `proof::scale`, `suite`, `mutants` and `attack_cmd`, 10 passed; `proof-evidence` 123 passed, 6 ignored, and `proof-core` 300 passed, both with the machine alone; `proof-change` 29 passed in a shared slot. The whole leg at the join I did not run.
- `readme-m3.patch` **applies** (`git apply --check`); `readme.patch` does not (hunk at line 128).
- **README, the paragraph "Rules version 5, in part" (about line 182), is false after the join whichever patch is applied.** It says "Of the attack suites `oracle` and `invariants` run them", which the suites lane ends; `readme-m3.patch` keeps that sentence and replaces only the one after it. The sibling inspection found that `P5c/docs.py … readme` and `readme-m3.patch` exclude each other. Write the paragraph by hand from both.
- `proof-specs.md`: 1,118 ids, none twice. PROOF-692, 693, 694 are used by this lane alone; 688 to 691 and 695 to 699 stay free. PROOF-1303 is `[ ]` on suites and `[x]` here; the join has `[x]`, which is right. `BREAKS.md` ends at B-111 on all three; **B-112 is free**.
- **`M-LIMIT-CHAIN-OF-THE-MANIFEST`** (suites, `tests/proof-evidence/mutants.rs:689`, `mutants.txt:2160`) names `change::the_assembled_chain_has_three_operators_for_version_4_and_four_for_version_5`, a test of the base in `tests/change.rs:228` that assembles in process and cites `ENGINE-RUN` lines. The design's table calls its case "the test on the assembled chain in §9.7", and §9.7 gives that to PROOF-1303, whose test is this lane's `proof-change::a_life_of_the_version_before_has_three_operators_and_one_of_version_5_has_four` (threads of a real process over the manifest of `limits`). Both exist after the join. Decide one: name PROOF-1303's test in `killer()` and in `mutants.txt` and run that mutant again (after finding 1 is put right, or the mutant can be "killed" by the race), or keep the cheaper test and change the words of the design's row so that it does not point at §9.7.
- `tests/proof-evidence/tiers.rs:34`: the test is still called `attack_all_runs_all_ten_suites_…`; there are eleven. The name stays by the rule that no test name is lost; the author says so.
- Lists and counts I searched in the joined tree (`ten suites`, `10 suites`, lists that end `oracle, determinism`): the usage text, `Suite::ALL_IN_PROCESS`, `FAST_TIER`, PROOF-412 and the design's command table all have `change`. `BREAKS.md:2250` says "ten suites" in an old entry, which is history and stays.
- The leg after the join has 20 ignored (§5), and `proof-change` adds its two minutes to it until §6 is done.

## 8. Engine, and the rest

- `git diff --stat 0076ca87..78a4db83 -- crates conformance` is empty. No manifest and no `Cargo.lock` changes.
- `BREAKS.md` is unchanged. **I found no break of the program or of the harness**; no number taken. Finding 1 is a fault of a test, not of what it tests.

## Not verified

NOTVERIFIED
