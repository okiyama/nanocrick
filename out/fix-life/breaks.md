<!-- Lane fix-life, branch claude/fix-life. B-073, B-086 and B-087 take the place of the open entries of these numbers.
B-091 has the number the morning session set aside for it. B-NEW-fix-life-1 needs a number. -->

## B-073 A kill run repeated after its parent was killed failed on the life the first one left behind

- Class: harness
- Status: fixed
- Claim: R1; proof design §2.1, that a parent that was itself killed leaves nothing to clean up
- Found by: red team rt04-signals, rt06-extkill and rt14-concurrent, by hand; reproduced as R1 of `redteam-verify.sh`
- Reproduce: `card-year run --fixture short --dir D --kill-seed 7`, end it with `kill -9` or Ctrl-C while a life runs, and
  start the same command again at once
- What happened: expected, exit 0 with the digest `f689d401...`, or a refusal with 75. Observed, exit 1 or 74 in 5 of 6
  tries, with messages that blame the engine, such as `the survivor must be epoch 0, found 9`. No wrong digest came with
  exit 0.
- Root cause: each life has a process group of its own and did not notice that its parent was gone. The second parent
  removed the kill directory without asking whether a process works in it and made it again; the life reaches its files
  by path and wrote into the new one. Its locks were on the removed files. `attack` emptied its scratch directory in the
  same way.
- Fix: `dc5459d`. A life inherits the open, locked file `life.lock` and holds it from its first moment to its end. A kill run
  takes every `life.lock`, `lock` and `command.lock` below the old directory before it removes it, waits up to 60 seconds,
  and then refuses with `CARD-E-LOCKED` (75). A life ends itself with `SIGKILL` when the pipe on its standard input
  closes, which is when its parent is gone. Every other process of a suite inherits one lock file of the suite, for which
  the next command of that suite waits (NC-GYM-CARD-PROOF-106, 965 to 969, 975, 979). `72373da`: a lock counts only when the
  locked file is still the one at its path, since the lock on a file that was removed and made again keeps nobody out.
- Guard: `a_kill_run_whose_parent_was_killed_waits_for_the_life_left_over_and_then_gives_the_right_digest` in
  `gym/card-year/tests/proof-kill.rs`; `every_lock_file_at_any_depth_is_waited_for_and_then_held` in
  `gym/card-year/src/proof/rundir/process/tests.rs`;
  `a_process_that_outlives_a_killed_attack_keeps_the_next_one_out_until_it_is_gone` in
  `gym/card-year/tests/proof-core/checks.rs`; all seen to fail before the fix, at `2d67537`.
  `a_lock_file_that_was_made_again_during_the_wait_is_waited_for_as_well` in the same `tests.rs`, seen to fail at `0908867`.
  `a_life_that_was_asked_to_watch_its_input_runs_while_it_is_open_and_dies_by_sigkill_once_it_is_closed` in
  `gym/card-year/tests/proof-kill.rs`, seen to fail with the watching thread taken out.

## B-086 `attack kills` failed on a loaded machine because a sound life took longer than 60 seconds

- Class: harness
- Status: fixed
- Claim: none of R1 to R14; proof design §15 said that no verdict depends on speed
- Found by: red team rt13-clone, with `attack all --scale fast` on a machine under load
- Reproduce: `card-year attack kills --scale fast --case hostile-payments-seed-616` at a load at which a life needs more than
  60 seconds, for example bound to one core with `taskset -c 15` beside 40 busy loops on that core
- What happened: expected, a pass. Observed, exit 1 with `the reference run ran past its time limit and was killed`, without the
  limit. The same command passed at a lower load.
  After the fix it passes on the starved core with a life of 98 seconds.
- Root cause: a fixed limit on the whole duration of a life, 60 seconds at `fast`, which measures the machine.
- Fix: `dc5459d`. A life of `kills` or `barriers` is stopped only when no file of its run directory changed for its quiet limit
  (300 seconds at `fast`, 900 for the command), counted in looks and not by a clock; the message names the limit and the
  directory (NC-GYM-CARD-PROOF-115 to 117, 665, 970, 971, 978). The processes of the other suites keep a limit on their
  whole duration; §13.2 and §15 say so.
- Guard: `a_life_that_runs_far_past_its_limit_is_left_alone_while_a_file_below_its_directory_changes` and
  `a_life_that_stands_still_is_killed_and_the_message_names_the_limit_and_the_directory` in
  `gym/card-year/src/proof/rundir/process/tests.rs`, both seen to fail before the fix, at `2d67537`.

## B-087 A mistyped `--case` deleted the evidence of the last failure, and suites that ended together lost rows of `RESULTS.md`

- Class: harness
- Status: fixed
- Claim: none of R1 to R14; that a refused command changes nothing, and that `RESULTS.md` lists every recorded run
- Found by: red team rt01-cli and rt14-concurrent, by hand; reproduced as R6 and R30 by the coordinator
- Reproduce: `mkdir -p target/tmp/attack-sim; echo evidence > target/tmp/attack-sim/kept; card-year attack sim --scale fast
  --case nope; ls target/tmp/attack-sim`. For the rows: two `card-year attack SUITE --record` that end within one `fsync`
- What happened: expected, a refusal that removes nothing, and a row for each suite. Observed, exit 64 and `kept` gone; and
  rows missing for suites that exited 0, or exit 74 with `RESULTS.md: No such file or directory`.
- Root cause: `attack` emptied the scratch directory before the suite looked at the case id. The writers of `RESULTS.md` read
  the file, wrote one shared temporary name and renamed it, without a lock.
- Fix: `dc5459d`. With `--case` the older scratch directory is set aside and comes back whenever no case ran. A writer locks the
  directory of the results file from before it reads, for `--record` also from before it works out the revision, until the
  new file is in place; it waits up to 60 seconds, then exits 75 and still prints what it could not record
  (NC-GYM-CARD-PROOF-972 to 974, 976, 977). `72373da`: `NC_CONFORMANCE_TIMEOUT_S` is read before the directory is touched; a
  mistake in it had counted as a failed case and so removed the older evidence.
- Guard: `a_mistyped_case_removes_nothing_of_any_suite` and
  `whatever_moment_a_replay_was_killed_at_the_older_or_the_newer_evidence_is_whole_after_a_refusal` in
  `gym/card-year/tests/proof-core/checks.rs`;
  `rows_and_sections_written_at_the_same_time_are_all_in_the_file_afterwards` in
  `gym/card-year/tests/proof-evidence/evidence.rs`; all seen to fail before the fix, at `2d67537`.
  `a_variable_that_cannot_be_read_refuses_the_command_before_the_evidence_is_touched` in `checks.rs`, seen to fail at `0908867`.

## B-091 A test of `attack external` failed on a loaded machine because a child had not ended within 3 seconds

- Class: harness
- Status: fixed
- Claim: none of R1 to R14; proof design §15, that no verdict depends on speed
- Found by: lane fix-life, in one run of `proof-evidence` at a load near 100; 41 runs after it passed
- Reproduce: in `a_life_that_ended_before_its_kill_is_told_from_one_that_was_killed` as it is at `89d5985`, put `sleep 4;`
  before a script, for example `sleep 4; exit 0`, and run it
- What happened: expected, `Finished` or `Failed`. Observed, `Killed`. In the run on the loaded machine it was the script that
  ends itself with `SIGSEGV`.
- Root cause: the test gave `kill_life` a fixed delay of 3 seconds and took for granted that a new shell has started and ended by
  then. When it has not, the kill lands and `Killed` is the true answer: the test was wrong, not the suite. No log of the first
  failure shows how far the shell had got, so that it failed in this way is inferred from the planted delay.
- Fix: `72373da`. `kill_after` takes the pause before the kill as a function of the child's number, and `kill_life` passes it the
  delay. The test's pause ends when `/proc/<id>/stat` shows that the child has ended. The test beside it,
  `a_kill_from_outside_ends_the_whole_process_group_of_a_life_with_signal_9`, relied on the same 3 seconds and now waits until
  its script has written the number of its child.
- Guard: both tests, in `gym/card-year/tests/proof-evidence/external.rs`; they pass with `sleep 4;` planted in every script.

## B-NEW-fix-life-1 A unit test of the kill run failed on a loaded machine because a killed process was not yet gone

- Class: harness
- Status: fixed
- Claim: none of R1 to R14; that a test fails only for a defect
- Found by: lane fix-life, in its first full run of the unit tests on 25 December, on two cores shared with other builds
- Reproduce: no command makes it happen each time: the unit test
  `a_life_past_its_time_limit_is_killed_with_its_children_and_fails_the_run` as it is at `7207b38`, on a machine with more
  busy processes than cores
- What happened: expected, a pass. Observed, `the life's child outlived it`, with the child in state `R` and the exit code 9
  already entered in its `/proc/<id>/stat`: the kill had reached it.
- Root cause: `SIGKILL` goes to the whole process group at once, but a process dies only when it next gets the processor. The
  test read the child's state once, right after the life itself had been waited for. The suite was right and the test wrong.
- Fix: `905a7bc`. The test looks again for up to 10 seconds. The child sleeps for 600, so one that the kill missed still
  fails the test.
- Guard: the test itself, in `gym/card-year/src/proof/parent/tests.rs`
