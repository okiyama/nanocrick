# Red team rt13-clone: an engineer with a fresh clone

Clone of `cc/card-year` at `96926b4`; own release build, `CARGO_BUILD_JOBS=6`, ext4, WSL2. All times are seconds by
`/proc/uptime`, on a machine shared with the other red-team agents (load 0.3 for the first command, then 20 to 67), so
they are not measurements of the program. Raw outputs: `redteam/rt13-clone/out/`, all times in `out/times.log`.

No digest, count or phrase that the README shows differs from what the clone printed.

## Findings

F1 to F3 were each seen twice. Only F1 starts from an empty directory each time; F2 and F3 are static text.

### F1. `attack kills --scale fast` reports FAILED on a slow machine, on correct software
- Command: `cargo run --release -p nc-gym-card --bin card-year -- attack all --scale fast`, exit 1:
  `suite kills, scale fast: FAILED`, 10 passed, 2 failed (`hostile-payments-survivor-0`, `hostile-payments-seed-616`),
  each `the reference run ran past its time limit and was killed`.
- Shorter: `... attack kills --scale fast --case hostile-payments-seed-616`: exit 1 after 64.9 s at load about 60; the
  same command exit 0 after 50.8 s at load about 40. `hostile-payments-survivor-0` alone passed (80.3 s).
- Cause: a fixed 60 s per life at `fast` (`gym/card-year/src/proof/rundir.rs:185`, proof-design.md §5.1, PROOF-117).
  `NC_CONFORMANCE_TIMEOUT_S` does not reach it, and the message does not say 60 s. README.md:110 says all nine suites
  passed and mentions no limit. No digest was wrong. It is a false alarm caused by load; an idle machine was not tried.

### F2. BREAKS.md:259 (B-010) quotes a line the command no longer prints
- `... attack power --scale fast` (2 of 2 runs):
  `power cut, control: names not synced: 846 cases, 564 of them with an unsynced effect at stake, 2 refused with NC-E-SINK-SHORT, 2 broke a requirement`
- The entry says 564, 282, 1 and 1. Probable cause, not bisected: a later commit to the suite (`34d6661` cuts in all
  four partitions).

### F3. BREAKS.md:907 (B-042, fixed) names a guard test that does not exist
- `a_restarted_run_is_cut_..._to_the_end_of_its_first_commit` is not in the tree. `gym/card-year/tests/proof-sim/power.rs:856`
  has `..._to_the_end_of_the_stream`; `a5811f5` changed it. BREAKS.md:1441 has the right name.
- Every other test name in BREAKS.md (names of four words or more) either exists or is said to be an inspector's test
  kept outside the repository.

## Claims the files of the clone do not back
- BREAKS.md:1479, `attack mutants` at `8bbba11`: 52 killed. RESULTS.md has no row for `mutants`, although README.md:112
  says it lists every recorded run. Not rerun here.
- README.md:107, kills from outside are survived: RESULTS.md has no row for `external`. I ran it: passed, below.
- BREAKS.md:442, 0 allocations in 6,000,000 records: the counting allocator is not in the repository.
- 20 lines of BREAKS.md point at material outside the repository; for B-026, B-027, B-028 and B-030 the script "is no
  longer on disk". The file says so each time.
- The table *Attack runs* (RESULTS.md:269) gives revision and build but no platform. Every measurement has both.

## Breaks said to have no command that have one
- B-037 (open): `redteam/rt13-clone/b037.sh BINARY DIR` generates `short`, raises `clearings_beyond_range` from 60 to
  61, and `check-stream` says `well formed`, exit 0 (2 of 2). With the approved/declined split shifted by one,
  `check-stream` also passes and `run` exits 1 with `EgressRecords: required 418, found 419` (BREAKS.md:807 is right).
- B-021 (a) (open): `dlq.bin` as a link to `egress.bin` in a generated directory, then `run`: exit 1 with
  `DeadLetters: required 0, found 419` (2 of 2), as its status line says. The failed run still prints a digest, which
  proof-design.md §2.1 allows; `compare` exits 1.
- B-019 (open): `generate --accounts 1000000 --approvals-per-account 4280 --start-date 2028-01-01 --end-date 2029-01-31`:
  exit 64, and `generate`'s own message also names only accounts and approvals, not the days.

## Stumbling blocks
- README.md:63, the year. Nothing says how long to wait, and nothing is printed until the end. Under load: 549 s, then
  1,563 s with kills. RESULTS.md's 58.7 s (line 172) is a run over an existing stream. The README's command first
  generates the stream, and the kill command first runs the oracle over the whole year (more than 4 CPU minutes here,
  under load, before the first process started). A separate `generate --world year` had not finished when I stopped it
  after about seven minutes under load.
- README.md:112 names `cargo test -p nc-gym-card -p nc-gym-card-oracle` without a duration. proof-design.md:1114 budgets
  5 minutes; my dispatch says it takes fifteen. Not run.
- The README does not mention `gym/card-year/rerun.sh`, the way to regenerate RESULTS.md. The commands printed there
  (`card-year measure ...`) need the binary on the path, and by the script's comments a plain build carries no revision.
- README.md:9 asks for "a Rust toolchain" and names no version; Cargo.toml sets no `rust-version`. The crates came from
  this machine's cargo cache, so a build without one was not tested.

## What agreed

| What | Exit | Seconds |
|---|---|---|
| README 1, `run`, build included (cargo: 30.2 s) | 0 | 32.7 |
| README 2, `--kill-seed 7`, 25 kills, same digest | 0 | 8.4 |
| README 3, `check` / `compare --epochs all` | 0 / 0 | 0.2 / 4.8 |
| README 4, both reports | 0 | 0.2 each |
| README 5, year / year with 25 kills, digest `4f32e07e...` as in RESULTS.md | 0 / 0 | 549 / 1,563 |
| `--world payments` / with 25 kills, digest `9d2750f6...` | 0 / 0 | 17.9 / 52.5 |
| The printed `--kill-at` arguments replayed without the seed: same survivors, same digest | 0 | 25.4 |
| `attack all --scale fast`: 8 of 9 suites passed, case counts as in RESULTS.md; `kills` is F1 | 1 | 949 |
| `attack external --scale fast`: 40 of 40 kills landed, 4 cases passed | 0 | 393 |
| `cargo test -p nc-gym-card-oracle`, build included: 165 passed | 0 | 43.6 |

- BREAKS reproductions: 16 cases of `attack engine` for B-001 to B-004, B-006 to B-009 and B-012, `n13-moved` among
  them, each printed the line the file quotes (5.6 to 33.7 s each). B-010 is F2.
- README, "damage to output already committed is not noticed": one byte of `egress.bin` changed on `short`: `run`
  exit 0 with another digest, `compare` exit 1 naming record 100, `check` 0 violations. As stated (1 try).
- All relative links and anchors resolve in the root README, the card year README, BREAKS.md, RESULTS.md,
  proof-design.md and card-year-design.md. Every commit named in BREAKS.md is in the branch's history. No step needed a
  git-ignored file or a directory made by hand. The tracked files of the clone stayed unchanged.

## Not done
The whole `nc-gym-card` test suite; the scales `release` and `long`; `attack mutants`; `measure` and `rerun.sh`;
reproductions that need an old revision or a planted defect (B-013, B-018, B-033, B-047, B-061 to B-063); an idle
machine; a machine without a cargo cache.

For two short periods three processes of mine ran at once instead of two: a kill case beside `attack power` and the
year, and `generate` beside the year or a kill case.
