# Lanes, night of 24 to 25 December 2026

State of each lane as the morning session's `HANDOVER.md` and `MORNING-LANES.md` left it. Branches are `origin/<branch>` in the canonical clone. Reports are in `/home/claude/nc/out/run-notes/reports/`. "WIP" heads are untested snapshots made at the shutdown.

## Landing queue (merge order: oracle-year, fix-export, fix-files, fix-life, kills-v2, barriers-v2, attacks-v2, io-errors)

| Lane | Branch, head | Kind | Reached | Left to do |
|---|---|---|---|---|
| oracle-year | `cc/m-oracle-year` `e163cb9` | attack lane | STOP C, inspected, nothing blocking | Merge the card-year line in and run its tests on the merge. Its claim of three seeds at 367 savepoints has no saved output: a year run takes many minutes on this machine, so run one seed at all 367 savepoints detached, keep the log in your output folder, and say plainly what was not rerun. Reports `m-oracle-year-A/B/C.md` |
| fix-export | `cc/m-fix-export` `8701f6d` | fix lane: B-075, B-076, B-085, B-082b, B-089 | STOP C; three blocking findings answered, recheck not finished | Confirm each answer by planting the defect; finish. Reports `m-fix-export-A.md`, `-C.md`, `fix-export-breaks.md` |
| fix-files | `cc/m-fix-files` `e6ccf89` | fix lane: B-074, B-077, B-078, B-079 | STOP C; two blocking findings answered (wrong digest after a changed run died), recheck not finished | Same. Reports `m-fix-files-A.md`, `-C.md`, `fix-files-breaks.md` |
| fix-life | `cc/m-fix-life` `7567d05` WIP | fix lane: B-073, B-086, B-087 | Findings C1 and C2, test gaps and a flaky test (entry B-091) were in work | Finish them. Merges before kills, barriers and attacks. Reports `m-fix-life-A.md`, `-C.md`, `fix-life-breaks.md` |
| io-errors | `cc/m-io-errors` `7cd4ff2` | attack lane | STOP C, 0 blocking | Check whether the repair of the directory that is never synced again (entry B-092) is complete. Reports `m-io-errors-A/B/C.md`, `io-errors-breaks.md` |
| kills-v2 | `cc/m-kills-v2` `083ef95` | attack lane | Inspected, nothing blocking | Merge after fix-life. Reports `m-kills-v2-A/B/C.md` |
| barriers-v2 | `cc/m-barriers-v2` `a007ae2` WIP | attack lane | One blocking finding in work | Reports `m-barriers-v2-A/B/C.md` |
| attacks-v2 | `cc/m-attacks-v2` `0f2cfa8` WIP | attack lane | One blocking finding in work | Reports `m-attacks-v2-A/B/C.md` |
| sim-v2 | `cc/m-sim-v2` `256921d` | attack lane | STOP B: tests inspected, 5 blocking (`m-sim-v2-B.md`), no code | Close the five, then code. Reports `m-sim-v2-A.md`, `-B.md` |

Who owns what, so lanes do not collide: `fix-life` owns `parent.rs`, `life.rs`, `rundir.rs`, the time limit of a life and the lock on `RESULTS.md`; `fix-files` owns `src/run/` and the command `run`; `fix-export` owns `export`, `check`, `report`. Already merged into the card-year line: `alloc`, `fix-limits`, `fix-manifest`.

## Engine proposals (branch `claude/prop-<name>`; never merged by anyone here)

| Lane | Branch, head | For | Reached | Left to do |
|---|---|---|---|---|
| prop-first-commit | `cc/m-prop-first-commit` `14e7255` | B-072, both savepoints lost | Design inspected (`m-prop-first-commit-A.md`), failing tests committed | Tests inspected in your head against that report, then the code, to STOP C. Repro `run-notes/repros/b072-both-images/` |
| prop-tickdirty | `cc/m-prop-tickdirty` `d1b5a75` | B-047, the tick handler marks the pages it changed | Design inspected (`m-prop-tickdirty-A.md`), failing tests committed | The code, to STOP C. Spike on `origin/cc/spike-tick-dirty`, `reports/spike-tick-dirty.md` |
| prop-restore | `cc/m-prop-restore` `839d8ee` | B-012, B-009, B-002, B-006: refuse every image with epoch 0 | Code done; the inspection of the code was cut off (`m-prop-restore-C.md` is a stub) | A full inspection of the code, then close what it finds |
| prop-sinks | `cc/m-prop-sinks` `d433763` | B-003, B-063, B-010: sync the directory of an output file, refuse for good after a failed sync | Code done; the inspection of the code was cut off (`m-prop-sinks-C.md` is a stub) | The same |
| prop-sound-table | `cc/m-prop-sound-table` `ad75d41` | B-088, undefined behaviour reachable through `StateTable` from safe Rust | Decision draft and requirement lines only | Stays a draft for Julian |

## The late fee, rules version 3

Rules and three design leaves are inspected and merged on `cc/m-a6` (`cea9fd6`), with `cc/m-a6-ew` (`1999de9`, engine and world) and `cc/m-a6-proof` (`9e41b97`). Report `m-a6-A.md`; briefs `m-a6-rules.md`, `m-a6-leaves.md`, `m-a6-oracle.md`, `m-a6-pipe.md`, `m-a6-proof-lanes.md`. Two Python models of version 3 are in `run-notes/pyoracle-a/` and `pyoracle-b/`.

| Lane | Branch, head | Reached |
|---|---|---|
| a6-oracle | `cc/m-a6-oracle` `0258401` WIP | The Rust oracle for version 3, unfinished and untested |
| a6-pipe | `cc/m-a6-pipe` `075b00b` WIP | The pipeline for version 3, unfinished and untested |

## Decision drafts for areas that are not built (one page each, questions to Julian, nothing built)

| Lane | Branch, head | Area |
|---|---|---|
| sk-stand-in | `cc/m-sk-stand-in` `dd6f89d` | Stand-in processing |
| sk-approval-life | `cc/m-sk-approval-life` `2720869` | Expiry, reversal, clearing in parts |
| sk-interest | `cc/m-sk-interest` `1e54d33` | Interest, drafted as rules version 4 |
| sk-disputes | `cc/m-sk-disputes` `30001c7` | Disputes |
| sk-mid-year-rule | `cc/m-sk-mid-year-rule` `48ce52e` | A rule added in the middle of the year |
