# P5d: the suite `change` of rules version 5. State for the successor

Branch `cc/v5-change`, from `0076ca87`. Nothing is pushed by this lane. No line is marked `[x]`.
The plan is `../P5.md` (§3 the open lines, §7 the decisions). The rules for the machine are `RULES-28-dec.md`; `AGENTS.md` wins over both.

## Results of runs

All in `logs/`, with start, end, load and suspends in `logs/turn.txt`. The clones stand at `067ea2fa` with the files of the named commit copied in, so `turn.txt` says "dirty".

| Log | State | Result |
|---|---|---|
| `redA.log` | `067ea2fa` | 1 passed, 7 failed. Six are red for the reason of the test. Y15 was red because one expectation was wrong; it is no evidence for PROOF-1311. The operator count (1303) is green without new code. Both need their plants |
| `redB.log` | `0bcd2586` | all 21 tests of the suite red: no run is made, no plan, no report. Of `tiers::` 2 red, 10 green |
| `greenA.log` | `49c2c437` | 27 passed, 2 failed in 52 s (debug). The two: the Y15 row, and an end check that the test expected and that does not exist. Both expectations put right in `the commit after `eb908381`` |
| `suite-fast.log` | `49c2c437` | `attack change --scale fast`, release build: passed, 113 cases, 10 of 10 planned kills landed, 4 s |
MORE-RUNS

## Open lines

The plan's §3 and the spec files agree: 54 lines, and none of them is closed.

- `proof/proof-specs.md`, 16: PROOF-1298 to 1311, 1316, 1317.
- `rules/mid-year-rule-specs.md`, 38: SWITCH-007, 012 to 036, 040 to 042, 044 to 052.

Three lines are new and also open: PROOF-692 (a kill run refuses `--unchecked-change`, 64), 693 (a planned kill that did not land makes the comparison failed), 694 (`--raw` beside `--life-record`, 64). PROOF-695 is free. The next break number is B-112. No break has been found.

## Commits

| Commit | What | Evidence |
|---|---|---|
| `745df28a` | Design, §9.7 and §2; the three new lines | none needed |
| `067ea2fa` | Failing tests of the life record and the refusals, with an argument `--life-record` that does nothing | `logs/redA.log`, see *Results of runs* |
| `98e6d416` | The life record, the refusals | see *Results of runs* |
| `0bcd2586` | Tests of the suite, the judge and Y17, with stubs | `logs/redB.log`, see *Results of runs* |
| `49c2c437` | WIP: the suite | see *Results of runs* |
| `eb908381` | `README.md` put back, because `cc/v5-m3` changes it | the text for it is in `readme.patch`; apply it after that merge |

The code of `49c2c437` was drafted before the tests of `0bcd2586` were run. The commits are in LID order; the writing was not strictly so. Say this to the inspector.

## Done as code, by file

All under `gym/card-year/`.

- `src/proof/change.rs`: `change(&SuiteContext)`, the streams of a scale, the assertions, `report_of`.
- `src/proof/change/record.rs`: `LifeWriter`, which the probe writes with, and `LifeText::parse`, which reads it back.
- `src/proof/change/facts.rs`: `Facts::of`: the barriers, the offered ones, the requests, and at which epoch each case of SWITCH stands. Computed from the records and the tables of T0.
- `src/proof/change/runs.rs`: `plan(stream, facts, scale)` and `Maker::make`, which starts the processes.
- `src/proof/change/judge.rs`: `judge(&Comparison) -> Vec<Finding>` and `outcome`.
- `src/proof/change/report.rs`: the lines of SWITCH-042, 049, 050.
- Wired into `suite.rs`, `attack_cmd.rs`, `cli.rs`, `scale.rs` (five rows), and PROOF-412.
- `tests/proof-change.rs` and `tests/proof-change/{comparison,judge,year}.rs`.

Not touched: `matrix.rs`, `determinism.rs`, `kills.rs`, `mutants.rs`, `mutants/mutants.txt`, `tests/alloc.rs`, `crates/`, `conformance/`.

## How the suite is built

**The judge is a function.** It gets a `Comparison`: for each stream its facts, the digests of the oracle, and its runs. A run has the records of its lives, its digests, the responses of the last table and the violations found. It reads no file and starts nothing. So a test makes one complete comparison over Z with real processes and then changes one thing in memory for each row of Y17. A finding names its line and is *failed* or *not met*. Any failed one gives *failed* (exit 1), otherwise any other gives *incomplete* (exit 2, through `SuiteReport.unavailable`), otherwise *passed*.

**The kill in the commit of E** is planned as `commit:E:2`. Calls 0 and 1 of a commit sync the two sinks, call 2 is the first storage call. No image of E is valid then, so the next restore ends at the barrier before E, which SWITCH-026 asks for. A later call could leave a valid image of E, and the kill would not count.

**The other kills.** Reading: `source:E:P`, with P halfway between the two CHECKPOINTs. Restore: `restore:0:8`; a restore that finds two images has 17 calls. Later: `commit:X:after`, X the first epoch with a count above 0 (Y1: 40, Z: 54). That kill falls on the next call, usually a pull, so the life has read at least one record more than the barrier and the kill is *cut short*.

**A kill that did not land** is seen by the starter: the process must end by signal 9 and its evidence file must name the planned class, epoch and call (`is_at` in `runs.rs`). If not, `landed` is false, PROOF-693 is a failed finding, and the suite's fault count is short as well. Independently, SWITCH-046 compares the planned phase with what the life wrote.

**N2 and N3** are made by writing over the newest image between two lives, with a valid header. N3 keeps `WORLD.run_tag`, because `start` refuses a tag of 0. SWITCH-032 says "a table of zero bytes", so this is a deviation. Design §9.7 states it. Tell the inspector.

**Lives**: `card-year life`, one stage, batch 1, ring 1, `--unchecked-change`, `--life-record`, `--keep-images all`. Version 5 lives omit `--apply-rules`.

**Processes planned**: Y1 105, Z 133, `limits` 33 at `release` and 455 at `long`. Cases planned: 113 at `fast`, 127 at `release`, 338 at `long`. Kills planned: 10 at `fast`, 15 at `release` and `long`. These are counted by hand from the table; the floors in `scale.rs` rest on them.

## Not begun

- The plants. `plants.py` is written and covers all 57 lines; its edits apply to and compile at `49c2c437`. None has been run.
- The marks `[x]`. `@spec` notes are in the code and the tests already.
- `limits` at `release` and `long`, as a run.
- The whole leg, its names against `../m2/logs/leg2.log` (3,651 passed, 0 failed, 19 ignored; settle 208), with `names.py`.
- `FOR-INSPECTOR.md`.

## To look at first

- `tests/proof-evidence/tiers.rs` still has the test name `attack_all_runs_all_ten_suites_…`. There are eleven suites now. The name stays because no test name may be lost.
- `a_mistyped_case_removes_nothing_of_any_suite` in `tests/proof-core/checks.rs` now also runs `change` with an unknown case. It has not been run since.
- Decision 3 of the plan: if the suite adds more than two minutes at `fast`, propose a text change and take Z from `release` on.
- `a_limit_rule_that_is_wrong…` runs the simulated pipeline once for each barrier, four times over; `judged::` and `year::` make about 130 processes for each comparison. All of `proof-change` took 52 s in a debug build.

## Commands

Build first, then run under the lock:

```sh
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
cargo test -p nc-gym-card --test proof-change --no-run
held.sh NAME LIMIT cargo test -p nc-gym-card --test proof-change --no-fail-fast      # AT=dir for another clone
cargo build --release -p nc-gym-card
held.sh suite-fast 590 card-year attack change --scale fast                          # from a scratch directory
card-year attack change --scale fast --case Z-T2-commit                              # one run, with its T0
python3 plants.py CLONE apply ; cargo test … --no-run ; held.sh plants LIMIT python3 plants.py CLONE run [PREFIX]
```

The tests start `target/debug/card-year`. A build in the same tree changes a queued run, so queue runs from a clone with its own target directory.

- `held2.sh` is `held.sh`, but it starts nothing after the time in `BEFORE` (hhmm, 0810).
- `commit.sh` takes the message on standard input and adds the trailers.
- `mkred.sh`, `stub.py`, `strip.py`, `fix.py` made the stubs of `0bcd2586`. They are not needed again. `turnB.sh` was never run.

## Paths of this laptop

- `/home/julian/Projects/nanocrick-v5` (the worktree) and `/home/julian/Projects/nanocrick-notes`: in `held.sh`, `held2.sh`, `commit.sh`, `leg.sh`, `mkred.sh`, `turnB.sh`.
- `/home/julian/Projects/machine.lock`: the lock.
- `/tmp/claude-1000/s/932045526554/scratchpad/p5d.wiya/`: clones `run`, `runB`, `runC`, `runP`. All of it can be made again; nothing there is needed.
- `held.sh` counts suspends with `journalctl`; WSL may need another way.
