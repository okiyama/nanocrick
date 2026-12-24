## 8. Where everything is

**In the repository** (`~/projects/nanocrick`, branch `cc/card-year`, head `⟦HEAD⟧`, and `main` at the same
commit; worktree `~/projects/nanocrick-card-year`):

| What | Where |
|---|---|
| The five-minute path | `gym/card-year/README.md`; the root `README.md` has a short section that points to it |
| Every break, with seed or command, and its fix | `gym/card-year/BREAKS.md` (71 entries) |
| Measured numbers, with platform and clocks | `gym/card-year/RESULTS.md`; re-measure with `bash gym/card-year/rerun.sh` |
| Design: what the card year is, the landing order, tensions with the HLD | `docs/intent/gym/card-year/card-year-design.md` |
| The rules (what a purchase, a statement, a payment do), sources, house rules | `docs/intent/gym/card-year/rules/` |
| How the rules sit on the engine (operators, settlement step, slots) | `docs/intent/gym/card-year/engine/` |
| The generator and its parameters | `docs/intent/gym/card-year/world/` |
| The attacks, what each can and cannot see (§13.2) | `docs/intent/gym/card-year/proof/` |
| Code | `gym/card-year/src/` (`wire`, `ops`, `settle`, `run`, `world`, `proof`), oracle in `gym/card-year/oracle/` |
| The list of planted defects | `gym/card-year/mutants/mutants.txt` |

**Commands** (from the repository root; `card-year` stands for
`cargo run --release -p nc-gym-card --bin card-year --`):

```
card-year run --world year --dir target/card-year/year                  # the year, about a minute
card-year run --world year --dir target/card-year/year --kill-seed 7    # the same under 25 seeded kills
card-year run --dir target/card-year/demo                               # January, about a second
card-year check target/card-year/demo                                   # the invariants over the last image
card-year compare target/card-year/demo --epochs all                    # against the independent oracle
card-year report statements target/card-year/demo --account 7           # one account's statements
card-year attack all --scale fast                                       # nine attack suites, a few minutes
card-year attack engine --case n13-moved                                # one engine finding, shown
cargo test -p nc-gym-card -p nc-gym-card-oracle                         # the card year's part of the gate
bash gym/card-year/rerun.sh                                             # measure January again (quiet machine)
bash gym/card-year/rerun.sh --world year --runs 1                       # measure the year again
```

A `run` in a directory that already holds a finished run resumes at its end and prints the digest at once; add
`--fresh` or use a new directory to run again. I left no run directory behind, so each command above starts from
nothing.

**Outside the repository** (`~/projects/card-year-run/`, not in git, safe to delete once read):

| What | Where |
|---|---|
| This report | `REPORT.md` |
| Every decision, grouped, with what was turned down | `DECISIONS.md` |
| The hourly log | `CHECKPOINTS.md` |
| Rulings as they were made, with reasons | `RULINGS.md` |
| The reports of the zero-context inspectors (specs, tests, code) | `reports/` |
| The briefs the agents were given | `briefs/` |
| Outputs of the runs this report quotes | `scratch/`: `record/` (the recorded suites and the year at the frozen head), `pay-full8.out` (all tests), `gate-final/` (the gate), `last/` (the planted defects and the largest scales, run after the gate), `measure-*.out`, `attack-long-kills.out`, `readme-walk/`, `year12/`, `scale/` (the growth probe), `extkill-year-31.out` |
| My helper scripts (clock, disk, gate, probes) | `tools/` |
| The Regulation Z texts as fetched from eCFR (third-party, not in git) | `~/projects/card-year-sources/regz/` |

The handoff folder `~/projects/card-year-handoff/` is as you left it.
