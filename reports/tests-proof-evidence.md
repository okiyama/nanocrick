# Inspection of the failing tests: lane `proof-evidence`

Worktree `~/projects/nanocrick-cy-proof-evidence`, uncommitted tests on `05b877b`. Requirement and design text
read in `~/projects/nanocrick-card-year`. The code in the lane is all `todo!()`, so "would pass" below is
reasoned from the tests; the two Cargo facts in N2 were measured.

## Counts
- Tests: 79 (evidence 18, external 28, mutants 24, tiers 9). Run: 0 passed, 60 failed, 19 ignored, 0 compile errors.
- The 60 fail on `todo!()`, on the missing `mutants.txt` (3), or on the missing `rerun.sh` (1). None passes early.
- Requirement lines in scope: 50. Every one is cited; every cited id exists.
- Lines whose only tests are ignored: 368, 410, 411, 412, 413, 415, 416, 524, 525. They wait for proof-core and
  proof-kill, some also for proof-barriers, proof-sim, proof-attacks, world-mutate and a change in proof-compare.
- Source scan (`--lib proof::scan`): 23 passed, with the lane's files in place.
- **BLOCKING 4. NON-BLOCKING 15. Forks 6.**

## BLOCKING

**B1. A `cargo` that dies without running any test counts as "killed".**
`mutants::the_output_of_cargo_tells_passed_failed_nothing_ran_and_out_of_time_apart` (PROOF-372, 373, 374) requires
`end("exit 101\n")` to be `(TestEnd::Failed(_), TestEnd::Failed(_))`. The line says "When **the test named for a
mutant** fails"; here no test started. `Failed` from `named` becomes `Fate::Killed`, exit 0.
- Implementation that survives: any nonzero exit is a kill. A lock error, a link error, a full disk or a killed
  rustc during the `named` call is then "caught by the named test". The earlier `compile` step stops ordinary
  type errors only.
- No test gives `run_mutants` a `Failed(vec![])`, or a `Failed` that names another test, from `named`.
- Smallest fix: for `named`, silence plus nonzero exit is `NothingRan` (then `Broken`), while `running 1 test`
  followed by death without a result is `Failed` (an abort in the test is a real kill). Add
  `echo 'running 1 test'; kill -9 $$` as the second case. The scripts `both_guarded` and `tier-case` print no
  `running` line, so accept a `test result:` line as proof too, or add the line to them.

**B2. The test of the revision contradicts the design.**
`evidence::a_revision_is_twelve_digits_with_a_plus_for_a_changed_tree` (PROOF-401) requires no `+` after a change of
`RESULTS.md`. §12.2: "with `+` for a changed working tree", without exception. The lane marked it `FORK`, but the
test already decides it. Smallest fix: a ruling; then either one sentence in §12.2 or drop the assertion after
`append_row` (and the `!cells[2].ends_with('+')` check in `attack_with_record…` still holds, see N12).

**B3. PROOF-410 is tested in the parser only.**
"When `card-year attack all` **runs**, it shall **run** every suite except…".
`tiers::attack_all_stands_for_every_suite_but_external_and_mutants` looks at `AttackArgs.suites`. I found no test of
the dispatcher `attack_cmd::attack` with more than one suite, here or in lane proof-core's worktree.
- Implementation that survives: `attack` runs the first suite only, stops at the first failure, or drops a suite
  that returned an error, and exits 0. This is a release tier that passes with suites skipped.
- Smallest fix (needs proof-core): `attack` takes the suite runner as a function; test that `all` calls the nine
  in order, that a failure or an `Err` in the second does not stop the rest, that the exit code is then nonzero,
  and that one report per suite is printed.

**B4. Two tests over the real `BREAKS.md` cannot be made green by this lane, and are not ignored.**
`evidence::every_entry_of_breaks_md_has_its_fields…` (403 to 406) and
`evidence::breaks_md_has_an_entry_for_each_behaviour…` (407, 408). `BREAKS.md` is not among the lane's files, and the
five missing entries (see answer c) describe attacks that do not run yet. §12.1: "An entry is written when a break
is confirmed". Left as they are, they push the lane to invent entries tonight.
- Smallest fix: `#[ignore = "needs lane proof-attacks, proof-sim and the coordinator's entries"]` on the second; for
  the first, the coordinator corrects B-005.

## Answers to the dispatch questions

### (a) Mutants
- **Never applied:** caught. A fragment missing, found twice, or in a missing file is `Broken`, exit 1. The scripted
  Cargo answers from the text of the copy, so a runner that does not edit gets `Passed`, not `Killed`.
- **Mutant that does not compile:** caught (`Broken`), and the compile must happen after the edit.
- **Left out of the run:** caught (`planned` against `fates`; an empty list is exit 1).
- **Unrelated failure:** not caught (B1). **Everything hangs:** not caught (N1). **Stale or wrong binary:** not tested (N2).
- "Caught by the named suite" rests on the one-test filter `--exact <name>` and on the exit status. Nothing checks
  that the failure was an assertion, or which one. The design does not ask for more than "the named test fails".

### (b) Kills from outside
- **No kill after the first commit:** the run fails (366, tested). **Every kill too late:** 100 draws, then failure
  (362, tested, bound included). A mix cannot hide it: late kills never count as landed.
- **Thin but passing:** nine of ten kills may land in process start or restore, as long as one follows a commit.
  The lines allow it. The report could print how many kills had a survivor.
- **Timing:** three real-process tests sleep (N4). The suite itself compares delays with one measured run; if that
  run was slowed by load, most kills come late and 100 draws may run out. That is a false failure, never a false pass.

### (c) Evidence files
- **Row "passed" for a suite that failed:** yes, by the design's columns. A suite that fails as a whole (assertion
  below its floor, unmutated copy failing, `cargo` missing) has `Failed` = 0 and reads like a pass (fork F1).
- **Row for a suite that did not run:** nothing tests `--record` with `unavailable` set.
- **Damage to other sections:** well tested, byte for byte, with CRLF, a missing last newline, a fenced
  false heading and a second identical write. `append_row` has no fenced-heading case (N6).
- **Interrupted write:** no test and no requirement line (N5).
- **`BREAKS.md` today** (identical in both worktrees), five entries, all nine fields present in each:
  - B-001 to B-004: class `engine` and status `open (…)` pass, if a remark in parentheses is allowed (fork F2).
  - **B-005 fails:** its Status is `fixed in the probe; carried into the design…`, not one of the four (405). If
    it becomes `fixed`, its Guard (`none yet (planned: …)`) names no existing test (404).
  - **407 fails for five of nine:** no entry for both images deleted (N4), a cleared CRC flag (N9), END_OF_STREAM in
    the middle (N10), an untagged image resumed (N12), and a sink's name lost in the lost-write model (`power`).
    Present: N1 = B-002, N2 = B-003, N3 = B-004, N11 = B-001.
  - 408 holds: B-003 is `open`.

### (d) Tiers
- Release and long: yes, see B3. Fast: yes, see N3.

## NON-BLOCKING (most useful first)

- **N1. A limit that is too short passes everything.** With `named_limit` below a normal run, each mutant is "killed by a
  hang" and the suite exits 0. No test fixes the limits `mutants()` uses, or requires the named test to pass on the
  unmutated copy under the same limit. Fix: require `guards_one on none` and `guards_two on none` before the first
  mutant, and a `TimedOut` there to be a failed baseline. `tiers::one_case_runs_alone…` must then grep the source:
  its `guards_two` fails on the unmutated copy as well, so today it also passes for a `--case` that applies nothing.
- **N2. No test runs a real Cargo, and two ways to run the wrong binary are real.** Tried on a tiny crate in scratch:
  (1) after a mutant was built, restoring the source with its old modification time left Cargo running the
  mutant's binary; (2) with one `CARGO_TARGET_DIR` for two copies, the unmutated workspace ran the binary of the
  mutated copy. `copy_workspace` keeps the copy's `target`, so (1) can carry a mutant into the next run's
  baseline; (2) could leave a mutant in the user's own build. The variable is not set on this machine now.
  Fix: assert that the scripted `cargo` sees a `CARGO_TARGET_DIR` inside the copy (or none), assert that a
  restored or copied file is newer than before, and add one test with real Cargo over a two-package workspace
  without dependencies.
- **N3. PROOF-412 is a text search.** `cargo_test_runs_each_suite…` accepts any unignored test whose body contains
  `kills(&` and `Scale::Fast`; `let _ = kills(&context(Scale::Fast));` satisfies it, and so does an early `return`.
  Fix: also require `.passed()` in the body. The suite tests of matrix, check and compare already have it.
- **N4. Sleeps.** `a_kill_from_outside_ends_the_whole_process_group…` fails if `sh` needs more than 1 s to write
  `started`; `appears` after the kill cannot help, since nobody is left to write. `a_life_that_ended_before_its_kill…`
  fails if `sh` needs more than 1.5 s to exit. The grandchild check can pass wrongly if the grandchild is slow.
  Fix: longer delays, and have the grandchild write its pid so that the test can look for the process.
- **N5. An interrupted write can lose `RESULTS.md`.** Truncate-then-write passes every test. Fix: write a temporary file
  and rename. Test: hard-link the file first, append, and require the link to hold the old text.
- **N6.** `append_row` has no case with `## Attack runs` inside a code fence, or with a table of another section after
  an empty *Attack runs*.
- **N7. `report` may drop `RunResult.failures`.** The report tests fail runs through an assertion only. A last life
  without a restore line has a failure text and may have no failed assertion; under `--case` no floor helps. Fix:
  push a text into `failures` of a right run and require `!passed()`, with floors and without.
- **N8. One mutant may cover many words.** `the_list_covers_each…` accepts a single entry under `src/proof/` that names
  all 12 `run-…` and all 5 `harness-…` words, and one entry for rules 6.1 to 6.4. Fix: one word per entry, or
  distinct ids per word; pin the file of each `harness-…` word (`probe.rs`, `parent.rs`, `compare.rs`, …).
- **N9.** `every_fragment…` checks only the last part of a test's name, anywhere in the package. A wrong module path or
  target shows up hours later as `Broken`. Check package and target too, and that the test is not ignored.
- **N10.** `a_run_that_left_a_mutant_or_a_silent_test_out…` never leaves a silent test out, and `MutantRun` has no field
  that would show it. `the_silence_of_the_checker…` covers the runner; rename the test or add the field.
- **N11.** `breaks` may skip a heading such as `## B-7` or `## B 008` in silence. `len() >= 5` stops noticing deletions once
  there are more entries. Require ids B-001 to B-n without gap or repeat.
- **N12.** `attack_with_record…` reads `found[0]` in both rounds, so the revision of the second row is never checked.
- **N13.** `each_suite_of_the_fast_tier_gives_its_cases_to_the_pool` searches for `run_cases(`, which a comment satisfies.
  `the_runs_and_their_lives_follow…` cannot see an overlap, as its comment admits: the types exclude it.
- **N14.** `a_failed_round_of_two_processes…` (525) runs the whole engine suite against a program that does nothing and
  calls `unwrap()`; an attack that returns `Err` fails it for another reason. It also depends on the words "at once"
  in another lane's text.
- **N15.** Not tried: a life that dies of another signal (`kill -SEGV $$` should be `Failed`); `Delays` with a length of
  zero; `run_all` when a run returns `Err` (369: is the directory kept?).

## Forks (not decided here)
- **F1. A suite that fails without a failed case, in *Attack runs*.** (i) The row shows passed n, failed 0, as §12.2's
  columns say. (ii) The row must show the failure, by a verdict column or a failed count of at least 1. No test
  chooses; (i) will be built.
- **F2. Status with a remark (405).** (i) Exactly one of the four words. (ii) The word, then a remark in parentheses. The
  tests take (ii); under (i) B-001 to B-004 fail as well.
- **F3. A life that ended with an error before its kill (361).** (i) "Already ended" in any way: clear and draw again.
  (ii) Only a finished life; an error fails the run and keeps the directory. The tests take (ii); §5.7 supports it.
- **F4. "Each check of `card-year run` in §2.2" (378).** (i) The five of step 4. (ii) Also the refusals and expected
  values, 12 words. The tests take (ii), marked `FORK` in `mutants.rs`.
- **F5. Threads (413).** (i) Every suite but `external`, so `mutants` too. (ii) `mutants` is exempt, since §11.2 applies
  one mutant at a time. The tests take (ii).
- **F6. `+` in the revision (401).** See B2.

## Recomputed and found right
- Row sums: planned 30+12 = 42, landed 29+12 = 41, evaluated 100+23+0 = 123.
- Scripted run of ten kills: resume point 8, surviving header 8, next epoch 5, lives fresh 3 and resumed 6.
- Late kills: 19 draws and 9 clears for alternating steps; 100 draws when 90 come late.
- Streams, runs, kills and the bound of draws (359, 362); the columns of §12.2; the nine suites of `all`; the nine
  fields, five classes and four statuses; the nine behaviours of 407 against the attack ids of §10.

## Where I looked hardest, and what I did not check
- Hardest: how a `cargo` ending becomes a fate, `drive` against 361 to 367, and `BREAKS.md` against 403 to 408.
- Not checked: whether the design's mutants would be killed (no list exists yet); the 19 ignored tests beyond
  reading them; the bodies of other lanes; anything under `gym/card-year/oracle/src/`. The worktree's own copy of
  the design and specs is older than the current text, but the lane's spec groups and §5.7, §11.2, §12 and §15 are
  identical in both.
