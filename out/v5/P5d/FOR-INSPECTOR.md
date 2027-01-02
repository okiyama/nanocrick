# The suite `change` (rules version 5), for the inspector

Branch `cc/v5-change`, from `cc/v5-m2` (`0076ca87`). Head and results: section 3. Logs of this machine: `main-pc/`; of the laptop, where the suite was written: `logs/`. The plan is `../P5.md` §3 and §4 (P5d). `STATE.md` has the design of the suite by file.

## 1. What exists

`card-year attack change` makes changed runs of a year (rules version 4 up to a barrier, version 5 after it), kills some, makes five runs that must differ, and judges all against the run that applies version 5 throughout and against the oracle.

| Part | Where (`gym/card-year/`) |
|---|---|
| The suite, its streams, its report | `src/proof/change.rs`, `change/report.rs` |
| The runs and how a life is started | `src/proof/change/runs.rs` |
| The judge, a function that starts nothing | `src/proof/change/judge.rs` |
| What a stream has at each barrier | `src/proof/change/facts.rs` |
| The life record (`--life-record`) | `src/proof/change/record.rs`, `probe.rs`, `life.rs` |
| Refusals: `--unchecked-change` in a kill run, `--raw` with a record | `run_cmd.rs`, `life.rs` |
| Tests | `tests/proof-change.rs`, `tests/proof-change/{comparison,judge,year}.rs` |

Design: `proof-design.md` §9.7. New lines PROOF-692, 693, 694; 695 is free. Nothing under `crates/` or `conformance/`: `git diff --stat 0076ca87..HEAD -- crates conformance` is empty.

## 2. Three things to know first

1. **The code was drafted before its tests were seen red.** The commits stand in LID order (`0bcd2586` the tests, `49c2c437` the suite), but the suite was written before the tests ran. The red run `logs/redB.log` was made afterwards, against stubs. So that run shows that the tests fail without the suite, not that they shaped it. The plants carry the weight.
2. **The text of SWITCH-032 was changed on this branch** (`5306eee0`, decision D-991). It asked N3 to begin its second part with "a table of zero bytes". The suite keeps the 8 bytes of `WORLD.run_tag`, because `start` refuses an image whose tag is 0 (ENGINE-RUN-055). The line now says "zero bytes but for `WORLD.run_tag`"; the reason is in `mid-year-rule-design.md` §12. Rejected: zeroing the tag, which would need `start` to accept tag 0. The result is the one the page states for a table of zeros (`3ea43dc5…` at epoch 61), since the next TICK writes the tag. **The same line on `cc/line` still has the old words; the coordinator carries the change there.**
3. **`README.md` says nothing of the suite on this branch.** It was put back (`eb908381`) because `cc/v5-m3` changes it. The text is to be applied after that merge, from **`readme-m3.patch`**: `readme.patch` fails on `e09a6038` in hunks 2 and 3; `readme-m3.patch` has the same text and applies there (dry run only). It was not tried on a later merge.

## 3. Results on the main PC

i5-12600K under WSL 2 (kernel 6.18.58.1), `rustc` and `cargo` 1.99.1 (`main-pc/machine.txt`). `~/projects/clock.log` shows no backward step in any minute of the day's log. Times are from `/proc/uptime`; load, commit and clock of each run are in `main-pc/turn.txt`. "Alone" means the exclusive machine lock; other agents could still compile.

| Claim | Command | Commit | Result, log |
|---|---|---|---|
| The test put right in `c5651dd1` passes | `cargo test -p nc-gym-card --test proof-change -- --exact a_life_with_a_record_is_not_held_to_the_numbers_of_the_whole_stream` | `5306eee0` | 1 passed, `corrected.log` |
| All planted defects are found | `python3 plants.py CLONE apply`, then `run` | code of `64b8be45` | all rows red, every named test green without a plant, 1,481 s in a shared slot, `plants.log` |
| The suite passes at `fast` | `card-year attack change --scale fast` | `64b8be45` | 113 cases, 10 of 10 kills landed, **25 s** alone (laptop: 4 s), `suite-fast.log` |
| The suite passes at `release` | `card-year attack change --scale release` | `64b8be45`, again `78a4db83` | 127 cases, 15 of 15 kills landed, **54 s and 45 s** alone, `suite-release.log`, `suite-release-final.log`; equal but for the lines of the lives |
| The card-year leg is green | `cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast` | `78a4db83`, after `cargo clean` | 3,680 passed, 0 failed, 19 ignored, 964 s alone, `leg.log` |
| `settle` at release | `cargo test --release -p nc-gym-card --test settle` | `78a4db83` | 208 passed, `leg-settle.log` |
| No earlier test is gone | `python3 names.py ../m2/logs/leg2.log main-pc/leg.log` | `78a4db83` | 0 gone, 29 new (all in `proof-change`), no other result |

The commits `64b8be45` and `5306eee0` have the same code; the second changes text only.

`proof-change` took 123 s of the leg (debug build). Decision 3 of the plan sets two minutes as the limit at `fast`; this is at it. The tests make the comparison over Z several times; the suite itself is 25 s.

## 4. Lines and plants

All 57 lines are `[x]` (PROOF-692 to 694, 1298 to 1311, 1316, 1317; SWITCH-007, 012 to 036, 040 to 042, 044 to 052). `plants.log` names for each row the line, the plant, the test and the message of the failure. `off:LINE` switches the judgement of one line off; the other plants change the runs, the record or the report. I read each message: every one is about the planted behaviour, none is a time limit. Two need a word:

- `ALWAYS-FOUR` (PROOF-1303) fails with "ended before the pause": the version 4 life got four operators and refused the partition `1,1,1`, which is what the line forbids.
- PROOF-1309 has no plant of its own; its evidence is all the `judged::` rows together.

No plant stayed green. Reading the tests against the lines still showed four things that no assertion held, so `c7962405` adds them: each `E` tried in the report (SWITCH-042), a table that differs from T0 in the report (042), the words about a program made to deceive (049), and *failed* before *incomplete* (036). Their plants are `EPOCHS-LEFT-OUT`, `TABLES-LEFT-OUT`, `DECEIT-LEFT-OUT`, `INCOMPLETE-FIRST`.

They and four earlier plants of the two changed tests were run on the code and tests of `c7962405` (`main-pc/plants2.log`, `python3 plants.py CLONE run EPOCHS,TABLES,DECEIT,INCOMPLETE-FIRST,NO-PARAMETERS,SENTENCE,NO-INCOMPLETE,NOT-UNAVAILABLE`): eight rows red, both tests green without a plant. `DECEIT-LEFT-OUT` drops the whole third sentence and fails at "forged evidence", which the test asked for before; the new words in the same sentence have no plant of their own.

## 5. Look hardest at

- Whether the judge and the suite share a mistake: both use `Facts`. `z_has_each_case_…` holds the facts of Z to the page; those of `limits` are held only by the offered epochs, the days of July and the first limit.
- The two forgeries pass by design (PROOF-1310, §13.2).
- `tests/proof-evidence/tiers.rs` keeps a test name that says "ten suites"; there are eleven.

## 6. Not verified

- The scale `long` (455 lives over `limits`, 338 cases planned) was never run as a suite; only its plan is tested.
- The merge with `cc/v5`, `cc/v5-m3` or `cc/v5-suites`: not tried. Shared files are `scale.rs`, `README.md`, `proof-specs.md`.
- The whole gate of `AGENTS.md`, `attack all`, and the mutant list: not run on this branch.
- The laptop's red runs (`redA.log`, `redB.log`) were read, not repeated.
- No break was found; `BREAKS.md` is unchanged and B-112 not taken.
