# Lane fix-files, taken over on 25 December

Branch `claude/fix-files`, head `5e53c8f`. Not pushed. Break entries: `breaks.md`. Findings and defects by test: `FOR-INSPECTOR.md`.

## What was found on taking over

- The head `83c3ed1` ("WIP") was no lane work: it held twelve planted defects behind the variable `NC_PLANT`. It was pushed to GitHub at the stop. `a05ac84` reverts it; `git diff 98ba17e a05ac84` is empty.
- Two of the twelve passed every test (the comparison of a sink's length at a sync). A new test closes this, and it fails with each of them.

## Results (debug build, on a machine with a load of 15 to 35)

Commands: `nc-cargo test -p nc-gym-card --no-run`, then each test binary from `gym/card-year`. Logs in `logs/`, planted defects in `plants/`.

`proof-core`, the library's tests and the other suites ran at `45f930f`. The head differs from it only in `tests/run-start.rs` and the marks of the specs; `run-start` ran at the head.

| Target | Result |
|---|---|
| `run-start` | 105 passed, 1 failed (needs a user other than root), 1 ignored |
| `proof-core` | 188 passed, 1 failed (the same reason) |
| library, `limits`, `run-assemble`, `sync-calls`, `alloc`, `proof-check`, `proof-compare`, `proof-evidence`, `proof-kill`, `proof-barriers` | exit 0 |
| `proof-attacks` | **not finished** at 13:37 UTC: 64 of 90 tests reported, none failed. It was left running; `logs/proof_attacks.log` |
| `proof-matrix` | **not finished** at 13:37 UTC: 11 of 86 tests reported, none failed. Left running; `logs/proof_matrix.log` |
| January | `fd486ba3...`, the known digest (`logs/january.log`) |

The two failures are tests that take away write permission with `chmod`, which root ignores. Both pass on the same binaries when the process lacks `CAP_DAC_OVERRIDE` (`logs/no-dac-*.log`).

## Not verified

- Not run: `oracle` package, `ops`, `settle`, `wire`, `world-check`, `world-gen`, `world-mutate`, `world-params`, `proof-measure`, `proof-schedule`, `proof-sim`, the binary's own unit tests, and every release-scale or year-scale run.
- The red team's scripts `redteam-verify.sh` and `redteam-verify2.sh` were not run against this build.
- The cost of a look at the file's length for each push was not measured, in January or in the year.
- Nobody has inspected the merge or anything after `e6ccf89`.

## Decisions for Julian to look at

- A sink's length is compared before every push as well as at every sync. Turned down: at syncs alone, which leaves B-NEW-fix-files-1 open.
- Without a manifest, `run` refuses beside a leftover sink or digest, as `generate` does (made in the merge by the agent before).
- The requirement lines of the lane are marked `[x]`.

## Left open, and stated in proof-design §13.2

- Bytes of a sink changed without changing its length are not found by `run`.
- A sink cut between the comparison and the write of one push, under a run that dies before its next commit.
