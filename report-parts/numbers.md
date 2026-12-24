
## 5. Numbers

All of it is in `gym/card-year/RESULTS.md`, written by `bash gym/card-year/rerun.sh` (January, three runs) and
`bash gym/card-year/rerun.sh --world year --runs 1` (the year, one run); the script rebuilds the release binary
from the committed tree first. Platform: WSL2 (kernel 6.18.58.1) on the reference box, i5-12600K, ext4, release
build, revision `92e99d80f76d`. Nothing else was running. A timed run starts only when the one-minute load average
is at most 1.00; at the ends of timed runs it was at most 1.00 for January and 1.97 for the year, which is the
run's own threads. The load average of WSL does not see the Windows host. Every timed run reproduced its digest.
Durations are by the one clock of this machine that keeps the host's time (section 7).

| | January 2028, median of 3 runs (lowest to highest) | The year 2028, 1 run |
|---|---|---|
| Authorizations per second, whole process with files | 33,405 (29,262 to 33,932) | 4,304 |
| Records per second | 90,862 (79,593 to 92,295) | 13,044 |
| Wall time of the run | 902.0 ms (888.0 ms to 1.03 s) | 58.73 s |
| Decision in memory (validation, three operators, terminal stage), median | 0.2 µs | 0.2 µs |
| The same, 99th percentile | 0.3 µs (0.3 µs to 0.4 µs) | 1.3 µs |
| The same, 99.9th percentile | 1.1 µs (0.8 µs to 1.2 µs) | 5.0 µs |
| With files, batch of one: approved request read to its answer written, median | 1.0 µs (0.9 µs to 1.0 µs) | 2.3 µs |
| The same, 99th percentile | 8.2 µs (8.2 µs to 11.0 µs) | 21.2 µs |
| The same, 99.9th percentile | 118.2 µs (115.0 µs to 119.4 µs) | 53.7 µs |
| The same, slowest | 204.7 µs (157.3 µs to 212.4 µs) | 380.7 µs |
| With files, default batch: approved request read to its answer written, median | 21.3 ms (21.2 ms to 21.5 ms) | 169.5 ms |
| The same, 99th percentile | 48.3 ms (48.1 ms to 50.2 ms) | 430.7 ms |
| Pause for one savepoint, median | 17.6 ms (17.5 ms to 17.7 ms) | 162.9 ms |
| Pause for one savepoint, longest | 22.5 ms (22.3 ms to 31.0 ms) | 696.3 ms |
| One settlement step, median | 144.6 µs (144.5 µs to 144.6 µs) | 287.7 µs |
| One settlement step, longest | 3.1 ms (3.1 ms to 3.2 ms) | 30.8 ms |
| Restart after a kill: to the first record read | 47.1 ms (44.3 ms to 48.4 ms) | 346.7 ms |
| Restart after a kill: back at the record of the kill | 56.0 ms (52.2 ms to 57.8 ms) | 377.4 ms |
| CPU time per 1,000 authorizations, user | 17 ms (15 ms to 19 ms) | 133 ms |
| CPU time per 1,000 authorizations, system | 7 ms (6 ms to 10 ms) | 50 ms |

What the table says:

- **A decision is fast and stays fast.** A request passes validation, the three operators and the terminal stage
  in 0.2 µs at the median, and in 1.1 µs (January) or 5.0 µs (the year) at the 99.9th percentile, in memory. With
  files and a batch of one, the answer to an approved request is written to the output file 1.0 µs (2.3 µs in the
  year) after the request was read at the median and 118 µs (54 µs) at the 99.9th percentile. Written is not
  synced: an answer is durable at the next savepoint.
- **The savepoints set the throughput, not the decisions.** Whole process, files read and written: 33,405
  authorizations per second for January and 4,304 for the year. The year is slower per request because its table
  is eight times larger (132 MB against 16.6 MB) and every savepoint rewrites and rehashes all of it: any
  settlement step marks the whole table as changed (B-047). One savepoint takes 163 ms at the median and there are
  367 of them, which is about the whole run of 59 seconds; in January 32 savepoints of 17.6 ms are about 60 % of
  0.9 seconds. A settlement step itself takes 0.29 ms at the median. This is the first thing to change if
  the year is to grow, in the engine (rewrite only what changed) or in the card year (whose table holds the
  approval slots of the whole period); it is a cost, not a wrong result.
- **With the default batch an answer waits for its batch:** 21 ms at the median in January and 170 ms in the
  year. In a replay one pull brings up to 4,096 records that share its instant, so an answer waits for every
  settlement step and savepoint ahead of it in its pull. That is a property of the batch in a replay, not what a
  cardholder would wait; a batch of one is the setting for latency.
- **Restart after a kill:** from the start of the new process, 47 ms (January) and 347 ms (the year) until the
  first record is read again, most of it reading and verifying the image; 56 ms and 377 ms until the run is back
  at the record where it was killed.
- **Cost.** The year takes 184 ms of CPU time per 1,000 authorizations (133 ms user, 50 ms system), with all that
  the year does around them: clearing, posting, statements, payments and 367 savepoints. January takes 24 ms. At
  $0.05 for one CPU-hour, which is my assumption for a rented core and not a measurement, that is $0.0000026 per
  1,000 authorizations, about 780,000 times below the $2 that `MISSION.md` keeps as a yardstick. It is the compute
  of one process on one box and nothing else: no network, no second site, no key storage, no people. It says
  that the engine is not what would make a transaction expensive, and no more than that.

Not in `RESULTS.md`: the first look at growth, a probe on a loaded machine and outside the repository
(`tools/scale-probe.sh`, outputs in `scratch/scale/`). It is January with the year's rules and payments.

| Accounts | Records | Run | Peak memory of the run | Under 12 seeded kills |
|---|---|---|---|---|
| 10,000 | 652,778 | 7.0 s | 482 MB | 47 s, same digest |
| 100,000 | 6,544,635 (state table 1.66 GB) | 125.6 s | 4.76 GB | 540 s, same digest, 6.9 GB |

Both held the invariants at all 32 savepoints and equalled the oracle at the last one and over both output files.
The times of the two commands of section 1 for the year (165 and 211 seconds) were taken through `cargo run` on
eight cores while tests ran beside them; the 59 seconds above are the measured figure.
