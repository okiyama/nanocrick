# Draft of the version 5 part of `gym/card-year/RESULTS.md`

Every `<…>` is a gap with the run that fills it. Nothing here is a number until a run of the closing at the final head gave it.
Platform of every run: the reference machine, WSL2 on the i5-12600K, rustc 1.99.1. A time is taken with the machine alone among
tests; other sessions may have been compiling (say so in the text unless a quiet window was given).

## Runs of rules version 5   (goes between *Runs of rules version 4* and *Attack runs*)

Intro, to write from the runs: the small world `limits`, January 2028 and the year under rules version 5, the last two with the
default limit settings (500 accounts in 1,000 get a limit; read the other defaults from `LimitParams::default`). *Refused* counts
the requests declined with `DECLINED_LIMIT`, *expired* the approvals in that state at the end, *fees* the cents charged as late
fees. Not timed. Made on the reference machine under WSL2 (name it as *Attack runs* does). Which suites run what: no suite runs
January or the year at version 5. `compare --epochs all` held <which runs> against the oracle: <n> savepoints and both output
files equal. `check` found <n> violations in the last savepoint of <which>.

| Date (UTC) | Revision | Build | Command | Records | Epochs | Refused | Expired | Fees | Digest |
|---|---|---|---|---|---|---|---|---|---|
| <date> | <final code head> | release | `card-year run --world limits` | <11034> | <367> | <411> | <147> | <fees: report summary> | <a06ff7ac… must equal the pin> |
| | | | `card-year run --world limits --kill-seed 7` | | | | | | <same> |
| | | | `card-year run --rules-version 5` | <run> | <32> | <run> | <run> | <run> | <run: new> |
| | | | `card-year run --world year --rules-version 5` | <run> | <367> | <run> | <run> | <run> | <run: new> |
| | | | `card-year run --world year --rules-version 5 --kill-seed 7` | | | | | | <same as the row above> |

A second table or a sentence: `limits` changed from version 4 to 5 at epoch 1, 183 and 214 (`run --apply-rules 4 --stop-at-epoch E`,
then `run`): the digest of the first row each time; at 215 the change is refused with exit 64 (`CARD-E-VERSION`) and no file changes.

### The fourth operator

From the ignored test `scale_long_the_operators_of_the_year_are_timed_with_three_operators_and_with_four` of
`tests/proof-measure.rs`, release build, machine alone: `year` at version 4, the same records at version 5 with no limited
account, `year` at version 5 with default limits; three rounds in turn; in memory, one stage, default batch. Table: ms in the
calls of each operator, ms in all, ns for each record, the whole run. State the load at the start and end of each run and that
other sessions may have been compiling. One closing sentence with the difference, and that `measure` runs no stream of version 5.

## Attack runs   (rows appended by `attack <suite> --scale release --record` at the final code head)

`kills`, `matrix`, `invariants`, `oracle`, `determinism`, `change`. The sentence above the table gets the new revision and that
its rows were made on the reference machine. `mutants`: the whole list in parts, no row (the parts are not the command of a row);
*Surviving mutants* of `BREAKS.md` says what was run.
