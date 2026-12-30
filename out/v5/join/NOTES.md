# Notes of the joining step, rules version 5

- Work is done in a scratch clone (`join.3XiF/dev`), so that the worktree stays at `e667a48b` until the base leg has run there.
- **Suspend 14:14:53 to 15:12:46 on 30 December.** No test and no `card-year` run of mine was running: the base leg and the first
  run of the new tests were still waiting for the lock, only compilers ran. Nothing had to be repeated. `leg0.sh` and `hold.sh` write
  the number of suspend lines of the kernel log at their start and end.
- The code of the engine's part (RUN-210 to 227) was written before its tests, against the order of the workflow. Before the code the
  tests could only fail to compile (`apply_version` did not exist). The plants stand in for a red run.
- Decisions: see `FOR-INSPECTOR.md`.
