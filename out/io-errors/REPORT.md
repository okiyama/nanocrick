# Report, lane io-errors, branch `claude/io-errors`, head `928b9a2`

Verdict: the repair of B-092 is complete for the sinks, on files in memory. `--fresh` has a neighbouring break that is open (`breaks.md`).
See `FOR-INSPECTOR.md` for the commits and the assertions.

## Ran (debug builds, machine under load)
- `run-start`: 92 passed, 1 ignored (`run-start.log`). `sync-calls`: 1 passed (`sync-calls.log`).
- `proof-errors`: 70 tests. The whole run was cut off by its time limit (580 s) with 58 passed, 2 ignored and none failed
  (`proof-errors.log`). The ten that had not finished were run again (`rest.log`, `rest8.log`, copied while still running).
  Without a result at 15:07 UTC, not failed but not shown to pass:
  - `unsynced::a_loss_at_a_third_cut_at_only_one_cut_at_every_cut_or_with_another_code_is_an_ordinary_failure`
  - `unsynced::a_restart_that_succeeds_without_an_image_and_one_with_wrong_outputs_after_another_cut_turn_the_cases_red`
  - `unsynced::a_second_run_that_does_not_resume_from_the_unsynced_image_turns_the_cases_red`
  - `unsynced::an_engine_that_makes_the_restored_image_durable_turns_every_case_red_and_the_report_says_so`
  - `unsynced::an_engine_that_only_syncs_the_restored_image_repairs_the_kill_and_neither_failed_sync`
  - `unsynced::every_way_loses_both_images_and_each_case_says_that_it_shows_b_072`

## Not run
Every other card-year test target, the unit tests of the library (built, not run), the oracle package, scales release and long, and
any real file system with a failing sync.

## Decisions
- No program change: the repair already meets the new line NC-GYM-CARD-ENGINE-RUN-194.
- The `--fresh` break is recorded, not repaired. Turned down: a repair here, since it needs its own design and requirement lines.
- The break is held by a test that asserts it, not by an ignored test that would fail.
