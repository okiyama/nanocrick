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

