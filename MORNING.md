# The morning session, 24 December 2026 (live state; newest at the bottom)

Julian's message of 07:20 CST: go with the looser reading of `NC-CORE-RT-083`, get back to work, about three
hours, spend freely. He may cut the session off at any time, so this file is kept current after every landing.

**Rules that still hold:** everything of the night's kickoff (ext4 only; synthetic data; no engine file changes on
the work branch; `main` moves only after the full gate is green on a quiet machine; disk watched; nothing pushed
to GitHub's `main`).

## Heads

| Branch | Head | State |
|---|---|---|
| `main` (ext4) | `18e4c5e` | as the night left it; not pushed |
| `cc/card-year` | `96926b4` | + the ruling on `NC-CORE-RT-083` (docs only) |

## Tracks

| # | Track | State |
|---|---|---|
| 1 | Ruling on `NC-CORE-RT-083` written into the requirement, the runtime design and its decisions table | done, `96926b4` |
| 2 | Red team: 15 agents attack the landed third from the outside (reports `reports/redteam-*.md`) | dispatched 07:36 |
| 3 | A third model in Python, written twice independently from the rules text (`pyoracle-a`, `pyoracle-b`) | dispatched 07:36 |
| 4 | Seven attack lanes for the list of what was never attacked: `sim-v2`, `barriers-v2`, `kills-v2`, `attacks-v2`, `oracle-year`, `io-errors`, `alloc` (worktrees `~/projects/nanocrick-m-<lane>`, branches `cc/m-<lane>`; stops A design, B tests, C code, each inspected) | dispatched 07:45 |
| 5 | Engine proposals on branches of their own, never merged by me: `cc/m-prop-tickdirty` (B-047, with a measurement), `cc/m-prop-restore` (B-012, B-009, B-002, B-006), `cc/m-prop-sinks` (B-003, B-063, B-010) | dispatched 07:45, 07:52 |
| 6 | The late fee as rules version 3 (first part of area 6): rules leaf first, in `~/projects/nanocrick-m-a6` on `cc/m-a6` | rules author dispatched 07:45 |
| 7 | Decision sketches for the unbuilt areas, one file each under `docs/intent/gym/card-year/decisions/` on branches `cc/m-sk-<area>`: approval life, stand-in, mid-year rule, disputes, interest | dispatched 07:52 |
| 8 | The year at 10,000 accounts, once, plain and under 12 kills (`reports/redteam-rt16-growth.md`) | dispatched 07:52 |

## Log
- 07:47 `alloc`, `oracle-year` and the engine proposal `tickdirty` finished their designs (stop A); each went to a
  zero-context inspector. `oracle-year`: 6 blocking findings and 5 forks, all sent back with rulings (RULINGS.md).
- 07:48 My own run: the year against the oracle at all 367 savepoints (`morning/year-all.log`); `compare --epochs all`
  needs no kept images, which the night's notes had wrong.
- 07:50 A possible memory-safety hole in the engine's state table (a shared byte slice alive beside safe writes),
  noticed by the `tickdirty` author while reading: one agent checks it under miri (`reports/m-miri.md`).
- 08:18 The year equals the oracle at **all 367 savepoints**, every slot, both outputs (`morning/year-all.log`; run 1,113 s and compare
  703 s under heavy load).
- 08:49 The user: "Swapped to Opus, you've got 2 more hours, have at it!" So the window ends about 10:49 CST.
- 08:49 All first-wave agents had finished: 15 red teams, 2 Python models, miri probe, 5 sketches, 7 attack lanes at a stop, 3 engine
  proposals at a stop, the late fee rules.
- 08:53 Red team: 24 claimed breaks reproduced by me (`repros/redteam-verify*.sh`); one was partly wrong (R13: `check` does refuse another
  stream's `epochs.tsv` when the epochs differ), the rest hold.
- 08:56 Five fix lanes started; 08:57 rulings sent to all seven attack lanes and two proposals; 08:59 two new engine proposals
  (`first-commit` for B-072, `sound-table` for B-088).
- 09:00 Late fee rules (version 3): inspected, 0 blocking, 218 example values recomputed. Leaf designs under way.
- 09:02 `cc/card-year` = `07d780e`, pushed: B-072 to B-089 on record, all open.
- 09:03 Three mutation hunts started (money, harness, oracle and generator).
- First numbers of the commit cost (year, 1,000 accounts, this machine, quiet): engine as it is about 75 s, writing only changed chunks
  about 35 s, page marking 13 to 21 s (`morning/tickdirty-F/bench.out`).
- **09:06 USAGE LIMIT: subagents began to fail with HTTP 429 at 09:05.** The main thread still answered. Every committed lane branch `cc/m-*`
  is pushed; uncommitted lane work is in its worktree and, as a snapshot commit, in the local refs `refs/wip/<lane>`
  (`git show refs/wip/<lane>`). To go on later: resume an agent by its id (MORNING-LANES.md) with SendMessage, or give a new agent
  the lane's branch, its inspection report and the rulings in RULINGS.md.
- 09:14 **C: fell from 88 to 65 GB in 20 minutes although the virtual disk did not grow** (true length read from Windows: 197.5 GB). It stopped,
  and 2 GB came back, when the timing benchmark of `tickdirty` (175 MB/s of writes) was stopped. Likely Windows keeps copies of the overwritten
  blocks (shadow copies) or its page file grew (20 GB allocated); not decided. Consequence: no benchmark of the year beside other work.
- 09:16 Late fee (version 3): three design leaves merged on `cc/m-a6` (`272c1fc`); the first Python model for version 3 agrees with all 21 worked cases.
