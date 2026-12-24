# rt08-seeds: other populations

**No break found.** 573 combinations (567 distinct seeds) tried in the main sweep, 573 passed, 0 failed.
Two more seeds of the full-size year, bcc3e7e55e186021 and 73e9e84e5d481589, also passed `run`, `check` and `compare --epochs last` (three full-size years in all); the numbers below do not count them.

## What one combination is

Four commands in one new directory, in this order: `run --dir D` with the parameters; the same with `--kill-seed K`
(K random, in the log); `check D` (exit 0 and `violations 0`); `compare D --epochs all` (exit 0 and "egress and dead
letters are equal over their whole length"). The digest of the kill run must equal that of the first run, and exit 0.
D is deleted afterwards. The five seeds 0, 1, 7fff..., 8000..., ffff... are among those used; the rest are random.

Totals of the sweep: 13,610 kills asked for and 13,610 listed by the runs; 25,599 epochs compared with the oracle.

| World | 1 account | 2 | 7 | 33 | 100 | 1,000 | 5,000 |
|---|---|---|---|---|---|---|---|
| `slice`, rules 1 | 54 | 54 | 55 | 0 | 23 | 5 | 2 |
| `slice --rules-version 2` | 51 | 51 | 54 | 2 | 24 | 5 | 2 |
| `payments` (rules 2) | 53 | 52 | 52 | 1 | 22 | 5 | 1 |
| `year` (rules 2), and 1 with 10 accounts | 1 | 0 | 0 | 1 | 1 | 1 | 0 |

- 25 kills per combination; 5 or 10 with 5,000 accounts; 5 where parameters varied.
- 30 of these combinations also vary other parameters at random: ranges of 1 to 71 days beginning in 2000, 2027,
  2028, 2096 or 2099, settlement period 900 s to 86,400 s, 1 to 65,535 issuers, 1 to 20,000 merchants, cycle days, bursts
  up to 500 per 1,000, prompt clearing 0 to 1,000 per 1,000, submission step, candidates per day, and five payment
  settings (all but `--payer-classes` and `--payment-lead-weights`).
- The four small years had 25 kills each and all 367 epochs compared. The 1,000-account year in the table (seed
  `0000000000000000`, digest `b778bd6193e61099689da7fe31697adc43374a499815dcab77b4b580debf4ac9`) had `run`, `check` and `compare --epochs last`,
  as the dispatch asks, and no kills.

## Limits of this evidence

- **Sync calls were no-ops.** With about fifteen agents on one disk a small run took over a minute, nearly all of it in `fsync`.
  So the sweep ran the unchanged binary with `LD_PRELOAD=nosync.so`, which makes `fsync` and `fdatasync` return 0.
  Kills are `SIGKILL` to a process, which such calls do not affect. This says nothing about power loss, or about errors of these calls.
  Without the shim: 4 further combinations (`slice`, 1, 2, 7 and 100 accounts, 25 kills each) passed all four checks, and
  3 rows of the sweep were run again (plain `run` only) and gave the same digests. With the shim, `slice` and
  `payments` at their defaults give the two digests printed in the README.
- The population of 5,000 has only 5 combinations, 1,000 only 15. The weight is on 1, 2 and 7 accounts.
- The full-size year was far slower than a minute because of the machine's load, so there are few seeds of it.
- Pipeline and oracle were compared with each other. A misreading shared by both would pass here too.
- The kill count is the number of `--kill-at` lines other than `finish` that the runs printed, not an independent count.

## Controls

- One byte changed in a committed `egress.bin`: `compare` exits 1 and names record 7. So a difference is reported as one.
- `--approvals-per-account 100` for 1,000 accounts: exit 64, "the smallest sufficient value is 148". It leaves a
  new directory with an empty `command.lock`, as proof-design.md says. No combination of the sweep was refused for this reason.
- One byte changed in the newest image: `check` names the file, judges epoch 66, prints `violations 0`, then `failed: ...` and exits 1
  (twice). In the older image: `check` names the file and exits 0 (twice). Both as designed.
- **Observation, not claimed as a break:** `check` also prints `violations 0` and exits 0 when `egress.bin` is altered (twice). It judges
  the state only; the README leaves damaged output to the digest and `compare`.
- A directory in which only `run --kill-seed` was run cannot be compared: `compare` prints "epoch N was not committed by this
  run" for every epoch and "egress and dead letters were not compared". It does not claim equality.

## Not tried

Kills on a full-size year; topologies chosen by hand; hostile streams; `--payer-classes`, `--limit-bands`, `--limit-step`, `--categories`, `--hour-weights`,
`--activity-classes`, `--clearing-lag-weights`; more than 5,000 accounts.

## Files

In `~/projects/card-year-run/redteam/rt08-seeds/`: logs `main.tsv`, `mix.tsv`, `small.tsv`, `big.tsv`, `year.tsv`, `year2.tsv`, `year3.tsv`, all but the last two joined in `all.txt`, and
`unshimmed/main.tsv` (columns: number, set, seed, accounts, other parameters, run, kill, check, compare, digest, note, time);
scripts `sweep.py` and its later variants `sweep2.py` to `sweep6.py` (arguments: log, stop time, mode, workers); `nosync.c`.
Kill seeds come from an unseeded generator, so replay a row with the K in its log line, not by running the script again.
