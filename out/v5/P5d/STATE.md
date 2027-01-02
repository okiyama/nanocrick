# State on the main PC, 1 January 2027

Head `78a4db83`, clean, not pushed. All 57 lines are `[x]`. Results, plants and what was not verified: `FOR-INSPECTOR.md`; logs in `main-pc/`.

| Commit | What |
|---|---|
| `5306eee0` | SWITCH-032: zero bytes but for `WORLD.run_tag` (D-991). `cc/line` still has the old words |
| `c7962405` | Four assertions that the tests lacked (SWITCH-036, 042, 049) |
| `78a4db83` | 30 lines closed |

Left for others: the inspection; the joining with `cc/v5-m3` (then `readme-m3.patch`, not `readme.patch`) and `cc/v5-suites`; the scale `long`.

`main-pc/held.sh` replaces `held.sh` here. The scripts below are the laptop's and their paths were not changed.

Everything below is the laptop's state at `64b8be45`, kept for the design of the suite. Its "Open lines", "Not begun" and "To look at first" are out of date.

# P5d: the suite `change` of rules version 5. State for the successor

Branch `cc/v5-change`, from `0076ca87`. Nothing is pushed by this lane. 27 lines are marked `[x]`, 30 are open.
The plan is `../P5.md` (§3 the open lines, §7 the decisions). The rules for the machine are `RULES-28-dec.md`; `AGENTS.md` wins over both.

## Results of runs

All in `logs/`, with start, end, load and suspends in `logs/turn.txt`. The clones stand at `067ea2fa` with the files of the named commit copied in, so `turn.txt` says "dirty".

| Log | State | Result |
|---|---|---|
| `redA.log` | `067ea2fa` | 1 passed, 7 failed. Six are red for the reason of the test. Y15 was red because one expectation was wrong; it is no evidence for PROOF-1311. The operator count (1303) is green without new code. Both need their plants |
| `redB.log` | `0bcd2586` | all 21 tests of the suite red: no run is made, no plan, no report. Of `tiers::` 2 red, 10 green |
| `greenA.log` | `49c2c437` | 27 passed, 2 failed in 52 s (debug). The two: the Y15 row, and an end check that the test expected and that does not exist. Both expectations put right in `e527bbb7`, the second one again in `c5651dd1` |
| `suite-fast.log` | `49c2c437` | `attack change --scale fast`, release build: passed, 113 cases, 10 of 10 planned kills landed, 4 s |
| `green2.log` | `e527bbb7` | library, `proof-change`, `proof-core`, `proof-evidence`: 1,407 passed, 1 failed, 7 ignored in 117 s. The one is the end-check test again. It was put right in `c5651dd1`, and **that correction has not been run** |
| `plants-off.log` | `e527bbb7` with `plants.py apply` | 35 plants, each switches one line of the judge off: all red, every test green without them, 246 s |

The other plants (`plants-on`), the suite at `release` and the run of the corrected test came 20 seconds too late for the lock and were not started.

## Open lines

The plan's §3 and the spec files agreed on 54 lines: 16 in `proof/proof-specs.md` (PROOF-1298 to 1311, 1316, 1317) and 38 in `rules/mid-year-rule-specs.md` (SWITCH-007, 012 to 036, 040 to 042, 044 to 052). Three are new: PROOF-692, 693, 694. That makes 57. PROOF-695 is free. The next break number is B-112. No break has been found.

**Closed, 27.** Evidence: green in `green2.log`, red in `plants-off.log`; that log names the test and the plant of each. For PROOF-1309 the evidence is all the plants of `judged::` together.
SWITCH-012 to 017, 019 to 029, 035, 040, 041, 044, 046, 048, 051, 052; PROOF-1309, 1317.

**Open, 30.** Each has a test, and a plant in `plants.py` that has not been run.

| Lines | Plant (the name in `plants.py`) |
|---|---|
| SWITCH-007 | `COUNT-IN-MEMORY` |
| SWITCH-018, 045, PROOF-1304 | `SAYS-5`, `TABLE-EMPTY`, `NO-COMMIT-PHASE`, `NO-REACHED`, `SILENT-WRITE` |
| SWITCH-030 to 034 | the judge's half is red in `plants-off.log`; the half about how the run is made: `N1-IS-5`, `COUNTS-STAY`, `NOT-BLANK`, `N4-IS-5`, `N5-IS-5` |
| SWITCH-036, PROOF-1305 | `NO-INCOMPLETE` |
| SWITCH-042, 049, 050, PROOF-1307 | `NO-PARAMETERS`, `SENTENCE-LEFT-OUT`, `CLAIMS-UNPASSED`, `CLAIMS-SHORT` |
| SWITCH-047, PROOF-1298 | the judge's half of 047 is red; `NO-HASH` for the SHA-256 |
| PROOF-692, 694, 1303, 1311 | `KILL-RUN-UNCHECKED`, `RAW-RECORD`, `ALWAYS-FOUR`, `PAST-THE-LIMIT` and `TOUCHES` |
| PROOF-693, 1308 | the judge's half is red; `ALWAYS-LANDED`, `ALWAYS-5` |
| PROOF-1299 to 1302, 1306, 1310 | `NO-UNCHECKED`, `FIRST-LEFT-OUT`, `ANY-JULY`, `NO-LIMITS`, `LONG-IS-SHORT`, `NOT-UNAVAILABLE`, `KNOWS-FORGERY` |
| PROOF-1316 | `STILL-EXPECTS`; run the corrected test first |

## Commits

| Commit | What | Evidence |
|---|---|---|
| `745df28a` | Design, §9.7 and §2; the three new lines | none needed |
| `067ea2fa` | Failing tests of the life record and the refusals, with an argument `--life-record` that does nothing | `logs/redA.log`, see *Results of runs* |
| `98e6d416` | The life record, the refusals | see *Results of runs* |
| `0bcd2586` | Tests of the suite, the judge and Y17, with stubs | `logs/redB.log`, see *Results of runs* |
| `49c2c437` | WIP: the suite | see *Results of runs* |
| `e527bbb7`, `c5651dd1` | The Y15 row and the end-check test put right | `green2.log` for the first, nothing for the second |
| `64b8be45` | 27 lines marked | `plants-off.log` |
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

**Processes planned**: Y1 105, Z 133, `limits` 33 at `release` and 455 at `long`. Cases planned: 113 at `fast`, 127 at `release`, 338 at `long`. The run at `fast` confirms 113. Kills planned: 10 at `fast`, where all landed, 15 at `release` and `long`. These are counted by hand from the table; the floors in `scale.rs` rest on them.

## Not begun

- The plants that are not `off:`. `plants.py` covers all 57 lines. Its edits apply and compile at the head. Run without a prefix it does everything.
- `limits` at `release` and `long`, as a run.
- The whole leg, its names against `../m2/logs/leg2.log` (3,651 passed, 0 failed, 19 ignored; settle 208), with `names.py`.
- `FOR-INSPECTOR.md`.

## To look at first

- `tests/proof-evidence/tiers.rs` still has the test name `attack_all_runs_all_ten_suites_…`. There are eleven suites now. The name stays because no test name may be lost.
- `a_mistyped_case_removes_nothing_of_any_suite` in `tests/proof-core/checks.rs` now also runs `change` with an unknown case. It passed in `green2.log`.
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
- `sync.sh CLONE…` copies the worktree into clones. Use it, or touch the sources: cargo goes by file times, and a plain `rsync -a` leaves old builds in place.
- `mkred.sh`, `stub.py`, `strip.py`, `fix.py` made the stubs of `0bcd2586`. They are not needed again. `turnB.sh` was never run.

## Paths of this laptop

- `/home/julian/Projects/nanocrick-v5` (the worktree) and `/home/julian/Projects/nanocrick-notes`: in `held.sh`, `held2.sh`, `commit.sh`, `leg.sh`, `mkred.sh`, `turnB.sh`.
- `/home/julian/Projects/machine.lock`: the lock.
- `/tmp/claude-1000/s/932045526554/scratchpad/p5d.wiya/`: clones `run`, `runB`, `runC`, `runP`. All of it can be made again; nothing there is needed.
- `held.sh` counts suspends with `journalctl`; WSL may need another way.
