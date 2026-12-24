# Where the card year stands at the shutdown, 24 December 2026, about 12:25 CST

`cc/card-year` = `71529fc`, pushed. All 25 test targets of the card year passed on it (proof-sim once failed under load
and passed on the rerun: B-090). `main` = `18e4c5e`, pushed on 24 December. The full gate of AGENTS.md has not run since then.

Landed today: B-072 to B-090 recorded; alloc; fix-limits (B-080 to B-082); fix-manifest (B-083, B-084).

Not landed, all pushed as `cc/m-<name>`:
- oracle-year `e163cb9`: inspected, nothing blocking. Merges without conflict; tests of the merge not finished. The claim of
  three seeds at 367 savepoints has no saved output: run it again and keep the log.
- kills-v2 `083ef95`: inspected, nothing blocking. Merge after fix-life.
- fix-export `8701f6d`: three blocking findings answered, recheck not finished.
- fix-files `e6ccf89`: two blocking findings answered (wrong digest after a changed run died), recheck not finished.
- fix-life `7567d05` WIP: findings C1, C2, test gaps, flaky test (entry B-091) in work. Merge before kills, barriers, attacks.
- io-errors `7cd4ff2`: 0 blocking; the repair of the directory that is never synced again (entry B-092): check whether it is
  complete.
- attacks-v2 `0f2cfa8` WIP and barriers-v2 `a007ae2` WIP: one blocking finding each, in work.
- sim-v2 `256921d`: tests inspected, 5 blocking (reports/m-sim-v2-B.md), no code.
- Late fee: design `cc/m-a6`; oracle and pipeline WIP on `cc/m-a6-oracle`, `cc/m-a6-pipe`.
- Engine proposals `cc/m-prop-*`: for Julian to rule on; the inspections of restore and sinks were cut off.
- Decision drafts `cc/m-sk-*`.

Break texts for the merges: reports/<lane>-breaks.md, placed with tools/breaks-put.py. Suite: tools/suite.sh WORKTREE.
Merge order: oracle-year, fix-export, fix-files, fix-life, then kills-v2, barriers-v2, attacks-v2, io-errors.
WIP commits are untested.
