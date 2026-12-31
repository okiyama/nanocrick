# Notes of the joining step, rules version 5

- Work is done in a scratch clone (`join.3XiF/dev`), so that the worktree stays at `e667a48b` until the base leg has run there.
- **Suspend 14:14:53 to 15:12:46 on 30 December.** No test and no `card-year` run of mine was running: the base leg and the first
  run of the new tests were still waiting for the lock, only compilers ran. Nothing had to be repeated. `leg0.sh` and `hold.sh` write
  the number of suspend lines of the kernel log at their start and end.
- The code of the engine's part (RUN-210 to 227) was written before its tests, against the order of the workflow. Before the code the
  tests could only fail to compile (`apply_version` did not exist). The plants stand in for a red run.
- Decisions: see `FOR-INSPECTOR.md`.
- **`hold1`, 16:11:46 on.** One lock hold in three rounds. First round, tests red:
  - 21 of `change` and 13 of `proof-core`: the test world had `hold_days = 3`, and the generator refuses less than 5. Two more used
    end dates before the first day of the set `fees`. Mistakes of the tests.
  - `a_limit_does_not_let_the_epoch_before_it_be_repeated` (oracle): the test expected the outcome of a dropped record for an
    accepted CHECKPOINT. Mistake of the test.
  - `mutants::every_fragment_…`: a real effect. `Settlement::constants()` stood inside the text that the mutant M-SETTLE-MEMORY
    replaces. It has an `impl` block of its own now; the list of mutants is unchanged.
  Second round: 3 red (one plan with a byte count made up by hand; one count of late clearings on a stream that has none; the
  mutant again, whose fragment runs to the end of the block). Third round: all green.
- `e2e.log`, `readme.log`: end to end over the full sets, release binary, first round (`b1b9a122`). After it only the place of
  `Settlement::constants()` changed in the program.
- `versions-1-to-4-{base,head}.log`: 500 lines `same`, equal (sha256 `64dc682e…` of those lines on both sides).
- Cost of the look at the manifest before the lock, a finished `year` (98 MB) run again, load about 50: 4.5 to 5.1 s without a
  partition, 4.0 to 4.1 s with one. No cost to be seen above the noise.
- Violations by `check`: `fees` 542 (476 V3, 48 V2, 18 V4), `expiry` 80 (48 V3, 24 V2, 6 V18, 2 V4), `limits` 286 (253 V3, 24 V2,
  7 V4, 2 V18). `world/INSPECT.md` gives 288 for a version 4 run of another stream.
- The base leg was queued for the worktree. While it waited I pointed `leg0.sh` at a clone of the same commit `e667a48b`, so that
  the commits could go to the worktree.
- **Base leg** at `e667a48b`, 17:14:50 to 17:53:58: 3,154 passed, 5 failed, 17 ignored. The five are those the pipeline lane named.
- Plants, first run (17:14 end of `hold1`): 30 of 33 caught, control green. J24 survived for want of a test: the default directory
  name was held for versions 1 and 2 only. W1 and W2 show 0 tests run, because the filter named the file `limit_tests` and not the
  module `payments::limits`; that is no result. `hold2` runs the three again.
- A second reading of the open lines found four that hold: PROOF-004, 582, 585, 1051.
- **31 December.** `hold2` (12:14 to 12:16, no suspend): J24, W1 and W2 caught, `proof-core` 259 passed. Gate read: legs 1 to 4 of
  `gate/`, legs 5 to 9 of `gate-rerun5/`, both at `cad10849`. Names compared with the base leg: 5 renamed, 55 new, none lost.
- **Follow-up of the inspection** (31 December, 17:59 to 18:21, no suspend): four tests, PROOF-1318, six plants red, control green,
  leg 3,213 passed / 0 failed / 17 ignored. See "After the inspection" in `FOR-INSPECTOR.md`.
