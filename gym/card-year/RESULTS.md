# Results

The two sections of measurements are of revision `92e99d80f76d` on the reference machine, whose platform each of them states. They say nothing about the speed of a later revision or of another machine.

## Measurements

- **Platform**: WSL2, kernel 6.18.58.1-microsoft-standard-WSL2
- **CPU**: 12th Gen Intel(R) Core(TM) i5-12600K, 16 logical cores
- **Memory**: 27707252 kB
- **File system**: ext4 (run directories)
- **Revision**: `92e99d80f76d`, compiled into the program measured
- **Build**: release
- **Compiler**: rustc 1.99.1 (58cf8f9c3 2026-10-13), compiled into the program measured
- **WSL2**: the memory is the virtual machine's, and the load average does not see the Windows host, so a busy host passes the load bound unnoticed
- **Default topology**: partition 3, all three operators in one stage, and batch 4096
- **Clock**: `CLOCK_MONOTONIC_RAW` for every duration; the smallest step seen between two readings in a row is 100 ns
- **Clocks compared**: 104.771 s passed on `CLOCK_MONOTONIC_RAW` and 115.229 s on `CLOCK_MONOTONIC`, whose rate the kernel adjusts and which sleeps and most programs follow, from before the stream was made to after the last timed run; ratio 1.0998, the second to the first. The durations and rates of this section are by the raw clock
- **CPU time**: from `/proc/self/stat`, in ticks of 10 ms
- **Lock**: `target/card-year/measure.lock`, held exclusively over all timed runs
- **Load bound**: one-minute load average at most 1.00 at the start of a timed run
- **Highest load seen**: 1.00 at the ends of timed runs, 4.25 while waiting for one to start
- **Stream**: `slice`: 30131 authorizations, approved and declined, in 81955 records
- **Digest**: `fd486ba3d5e1e12f6c7e3750eb740aa0ccbf00f7e0b1a9a6d5596273088d193c`, reproduced by every timed run

Each number is taken from each run; the median, the minimum and the maximum are those over the runs, and the median of an even number of runs is the lower of the two middle values.
P6, stand-in latency, is not measured: the rules define no stand-in.

### P1: throughput

`card-year measure --results gym/card-year/RESULTS.md`

Stream `slice`, 3 runs, release build, WSL2; whole processes of `card-year run`, files read and written, default topology.

The wall time runs from before the process is started to after its exit.

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| authorizations per second | per second | 33405 | 29262 | 33932 | 3 |
| records per second | per second | 90862 | 79593 | 92295 | 3 |
| wall time of the process | µs | 901969.500 | 887959.100 | 1029673.300 | 3 |

### P2: decision latency without files

`card-year measure --results gym/card-year/RESULTS.md`

Stream `slice`, 3 runs, release build, WSL2; in memory, partition 3, batch 1.

The latency runs from the return of the pull that delivered the AUTH_DECIDE leg to the call of the next pull, for approvals and declines alike. These are service times: a replay offers no record while a commit or a settlement call runs, so a request arriving then would also wait for it (P3).

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| decision p50 | µs | 0.200 | 0.200 | 0.200 | 3 |
| decision p99 | µs | 0.300 | 0.300 | 0.400 | 3 |
| decision p99.9 | µs | 1.100 | 0.800 | 1.200 | 3 |
| decision maximum | µs | 37.000 | 29.200 | 47.400 | 3 |
| decisions measured | count | 30131 | 30131 | 30131 | 3 |
| one reading of the clock | ns | 14.672 | 14.646 | 15.131 | 3 |

### P2: answer latency with files, batch 1

`card-year measure --results gym/card-year/RESULTS.md`

Stream `slice`, 3 runs, release build, WSL2; files read and written, partition 3, batch 1.

The latency runs from the return of the pull that delivered the approved leg to the return of the push that wrote its answer. It counts approvals only: a declined request has no egress record. The answer is then written, and durable only with the next commit. These are service times: a replay offers no record while a commit or a settlement call runs, so a request arriving then would also wait for it (P3).

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| answer p50, batch 1 | µs | 1.000 | 0.900 | 1.000 | 3 |
| answer p99, batch 1 | µs | 8.200 | 8.200 | 11.000 | 3 |
| answer p99.9, batch 1 | µs | 118.200 | 115.000 | 119.400 | 3 |
| answer maximum, batch 1 | µs | 204.700 | 157.300 | 212.400 | 3 |
| answers measured, batch 1 | count | 20734 | 20734 | 20734 | 3 |

### P2: answer latency with files, default batch

`card-year measure --results gym/card-year/RESULTS.md`

Stream `slice`, 3 runs, release build, WSL2; files read and written, partition 3, default batch.

The latency runs from the return of the pull that delivered the approved leg to the return of the push that wrote its answer. It counts approvals only: a declined request has no egress record. The answer is then written, and durable only with the next commit. One pull brings up to 4096 records, and the engine pushes at each TICK and CHECKPOINT, so an answer waits for every settlement call and commit ahead of it in its pull, and for the settlement call of the TICK that follows it. This is a property of the batch size in a replay, not what a cardholder would wait. The decision itself is the table "decision latency without files".

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| answer p50, default batch | µs | 21320.000 | 21176.200 | 21471.200 | 3 |
| answer p99, default batch | µs | 48276.500 | 48081.600 | 50165.200 | 3 |
| answer p99.9, default batch | µs | 48778.600 | 48603.300 | 50686.200 | 3 |
| answer maximum, default batch | µs | 48788.500 | 48606.600 | 50690.000 | 3 |
| answers measured, default batch | count | 20734 | 20734 | 20734 | 3 |

### P3: commit pause and settlement pause

`card-year measure --results gym/card-year/RESULTS.md`

Stream `slice`, 3 runs, release build, WSL2; files read and written, partition 3, default batch.

A commit runs from the call of the egress sync that opens it to the return of the sync that closes it. A settlement call runs from the call of the settlement step to its return.

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| commit p50 | µs | 17567.900 | 17523.800 | 17726.100 | 3 |
| commit maximum | µs | 22452.300 | 22288.600 | 31036.400 | 3 |
| commits measured | count | 32 | 32 | 32 | 3 |
| settlement call p50, no statement cut | µs | 144.600 | 144.500 | 144.600 | 3 |
| settlement call maximum, no statement cut | µs | 3100.600 | 3051.600 | 3179.300 | 3 |
| settlement calls measured, no statement cut | count | 717 | 717 | 717 | 3 |
| settlement call p50, statements cut | µs | 152.400 | 150.000 | 152.600 | 3 |
| settlement call maximum, statements cut | µs | 185.200 | 169.400 | 197.700 | 3 |
| settlement calls measured, statements cut | count | 28 | 28 | 28 | 3 |

### P4: recovery time

`card-year measure --results gym/card-year/RESULTS.md`

Stream `slice`, 3 runs, release build, WSL2; from starting the process, files read and written, default topology, killed at the last record of the middle epoch's interval.

The first time runs from before the process is started to the call of its first pull after the restore, the second from the same instant to the call of the pull that starts at the record of the kill.

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| to the first pull after the restore | µs | 47108.700 | 44333.100 | 48389.000 | 3 |
| to the pull at the record of the kill | µs | 55979.600 | 52210.500 | 57835.600 | 3 |

### P5: compute per 1,000 authorizations

`card-year measure --results gym/card-year/RESULTS.md`

Stream `slice`, 3 runs, release build, WSL2; whole processes of `card-year run`, files read and written, default topology.

The CPU time is the difference between a reading before the process is started and one after its exit.

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| user CPU time per 1,000 authorizations | ms | 16.594 | 15.266 | 18.585 | 3 |
| system CPU time per 1,000 authorizations | ms | 6.969 | 5.973 | 9.624 | 3 |

## Measurements, year

- **Platform**: WSL2, kernel 6.18.58.1-microsoft-standard-WSL2
- **CPU**: 12th Gen Intel(R) Core(TM) i5-12600K, 16 logical cores
- **Memory**: 27707252 kB
- **File system**: ext4 (run directories)
- **Revision**: `92e99d80f76d`, compiled into the program measured
- **Build**: release
- **Compiler**: rustc 1.99.1 (58cf8f9c3 2026-10-13), compiled into the program measured
- **WSL2**: the memory is the virtual machine's, and the load average does not see the Windows host, so a busy host passes the load bound unnoticed
- **Default topology**: partition 3, all three operators in one stage, and batch 4096
- **Clock**: `CLOCK_MONOTONIC_RAW` for every duration; the smallest step seen between two readings in a row is 100 ns
- **Clocks compared**: 501.858 s passed on `CLOCK_MONOTONIC_RAW` and 551.926 s on `CLOCK_MONOTONIC`, whose rate the kernel adjusts and which sleeps and most programs follow, from before the stream was made to after the last timed run; ratio 1.0998, the second to the first. The durations and rates of this section are by the raw clock
- **CPU time**: from `/proc/self/stat`, in ticks of 10 ms
- **Lock**: `target/card-year/measure.lock`, held exclusively over all timed runs
- **Load bound**: one-minute load average at most 1.00 at the start of a timed run
- **Highest load seen**: 1.97 at the ends of timed runs, 1.64 while waiting for one to start
- **Stream**: `year`: 252812 authorizations, approved and declined, in 766032 records
- **Rules version**: 2
- **Digest**: `4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c`, reproduced by every timed run

Each number is taken from each run; the median, the minimum and the maximum are those over the runs, and the median of an even number of runs is the lower of the two middle values.
With fewer than three runs these three show no variation between runs.
P6, stand-in latency, is not measured: the rules define no stand-in.

### P1: throughput

`card-year measure --results gym/card-year/RESULTS.md --world year --runs 1`

Stream `year`, 1 run, release build, WSL2; whole processes of `card-year run`, files read and written, default topology.

The wall time runs from before the process is started to after its exit.

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| authorizations per second | per second | 4304 | 4304 | 4304 | 1 |
| records per second | per second | 13044 | 13044 | 13044 | 1 |
| wall time of the process | µs | 58725562.900 | 58725562.900 | 58725562.900 | 1 |

### P2: decision latency without files

`card-year measure --results gym/card-year/RESULTS.md --world year --runs 1`

Stream `year`, 1 run, release build, WSL2; in memory, partition 3, batch 1.

The latency runs from the return of the pull that delivered the AUTH_DECIDE leg to the call of the next pull, for approvals and declines alike. These are service times: a replay offers no record while a commit or a settlement call runs, so a request arriving then would also wait for it (P3).

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| decision p50 | µs | 0.200 | 0.200 | 0.200 | 1 |
| decision p99 | µs | 1.300 | 1.300 | 1.300 | 1 |
| decision p99.9 | µs | 5.000 | 5.000 | 5.000 | 1 |
| decision maximum | µs | 353.500 | 353.500 | 353.500 | 1 |
| decisions measured | count | 252812 | 252812 | 252812 | 1 |
| one reading of the clock | ns | 14.750 | 14.750 | 14.750 | 1 |

### P2: answer latency with files, batch 1

`card-year measure --results gym/card-year/RESULTS.md --world year --runs 1`

Stream `year`, 1 run, release build, WSL2; files read and written, partition 3, batch 1.

The latency runs from the return of the pull that delivered the approved leg to the return of the push that wrote its answer. It counts approvals only: a declined request has no egress record. The answer is then written, and durable only with the next commit. These are service times: a replay offers no record while a commit or a settlement call runs, so a request arriving then would also wait for it (P3).

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| answer p50, batch 1 | µs | 2.300 | 2.300 | 2.300 | 1 |
| answer p99, batch 1 | µs | 21.200 | 21.200 | 21.200 | 1 |
| answer p99.9, batch 1 | µs | 53.700 | 53.700 | 53.700 | 1 |
| answer maximum, batch 1 | µs | 380.700 | 380.700 | 380.700 | 1 |
| answers measured, batch 1 | count | 239448 | 239448 | 239448 | 1 |

### P2: answer latency with files, default batch

`card-year measure --results gym/card-year/RESULTS.md --world year --runs 1`

Stream `year`, 1 run, release build, WSL2; files read and written, partition 3, default batch.

The latency runs from the return of the pull that delivered the approved leg to the return of the push that wrote its answer. It counts approvals only: a declined request has no egress record. The answer is then written, and durable only with the next commit. One pull brings up to 4096 records, and the engine pushes at each TICK and CHECKPOINT, so an answer waits for every settlement call and commit ahead of it in its pull, and for the settlement call of the TICK that follows it. This is a property of the batch size in a replay, not what a cardholder would wait. The decision itself is the table "decision latency without files".

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| answer p50, default batch | µs | 169508.800 | 169508.800 | 169508.800 | 1 |
| answer p99, default batch | µs | 430717.200 | 430717.200 | 430717.200 | 1 |
| answer p99.9, default batch | µs | 556700.800 | 556700.800 | 556700.800 | 1 |
| answer maximum, default batch | µs | 884738.800 | 884738.800 | 884738.800 | 1 |
| answers measured, default batch | count | 239448 | 239448 | 239448 | 1 |

### P3: commit pause and settlement pause

`card-year measure --results gym/card-year/RESULTS.md --world year --runs 1`

Stream `year`, 1 run, release build, WSL2; files read and written, partition 3, default batch.

A commit runs from the call of the egress sync that opens it to the return of the sync that closes it. A settlement call runs from the call of the settlement step to its return.

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| commit p50 | µs | 162940.600 | 162940.600 | 162940.600 | 1 |
| commit maximum | µs | 696321.800 | 696321.800 | 696321.800 | 1 |
| commits measured | count | 367 | 367 | 367 | 1 |
| settlement call p50, no statement cut | µs | 287.700 | 287.700 | 287.700 | 1 |
| settlement call maximum, no statement cut | µs | 30819.200 | 30819.200 | 30819.200 | 1 |
| settlement calls measured, no statement cut | count | 8449 | 8449 | 8449 | 1 |
| settlement call p50, statements cut | µs | 387.100 | 387.100 | 387.100 | 1 |
| settlement call maximum, statements cut | µs | 656.700 | 656.700 | 656.700 | 1 |
| settlement calls measured, statements cut | count | 336 | 336 | 336 | 1 |

### P4: recovery time

`card-year measure --results gym/card-year/RESULTS.md --world year --runs 1`

Stream `year`, 1 run, release build, WSL2; from starting the process, files read and written, default topology, killed at the last record of the middle epoch's interval.

The first time runs from before the process is started to the call of its first pull after the restore, the second from the same instant to the call of the pull that starts at the record of the kill.

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| to the first pull after the restore | µs | 346701.000 | 346701.000 | 346701.000 | 1 |
| to the pull at the record of the kill | µs | 377395.500 | 377395.500 | 377395.500 | 1 |

### P5: compute per 1,000 authorizations

`card-year measure --results gym/card-year/RESULTS.md --world year --runs 1`

Stream `year`, 1 run, release build, WSL2; whole processes of `card-year run`, files read and written, default topology.

The CPU time is the difference between a reading before the process is started and one after its exit.

| Number | Unit | Median | Minimum | Maximum | Runs |
|---|---|---|---|---|---|
| user CPU time per 1,000 authorizations | ms | 133.340 | 133.340 | 133.340 | 1 |
| system CPU time per 1,000 authorizations | ms | 50.314 | 50.314 | 50.314 | 1 |

## Runs of rules version 3

January 2028 and the year under rules version 3, with the default late fees of 3,000 and 4,100 cents, and the year at version 2 beside them. The digest of that one is the digest of the measurements above, from another revision and another machine. Fees are the cents charged as late fees. These runs were not timed; they were made on the laptop that *Attack runs* names. No suite compares a year at version 3 with the oracle at every savepoint. No suite runs January at version 3 either; `card-year compare --epochs all` held a run of it at `8e652a0ee764` against the oracle, and all 32 savepoints and both output files were equal.

| Date (UTC) | Revision | Build | Command | Records | Epochs | Fees | Digest |
|---|---|---|---|---|---|---|---|
| 2026-12-31 | 78397d16a144 | release | `card-year run --rules-version 3` | 82448 | 32 | 44964 | `110d6ff54f686d66921d06c84b6638b2b74c3ad98d8e7d02a921985d74adf46d` |
| 2026-12-31 | 78397d16a144 | release | `card-year run --world year` | 766032 | 367 | - | `4f32e07e6f866edc9e0ec0c2e7a9d6a91f726f7eab20d75e895f5bb7fe63335c` |
| 2026-12-31 | 78397d16a144 | release | `card-year run --world year --rules-version 3` | 766007 | 367 | 5273954 | `2e485bd64917798b17961cf16ca4285b49763b5c00de301c88cf94235f01e191` |
| 2026-12-31 | 78397d16a144 | release | `card-year run --world year --rules-version 3 --kill-seed 7` | 766007 | 367 | 5273954 | `2e485bd64917798b17961cf16ca4285b49763b5c00de301c88cf94235f01e191` |

## Runs of rules version 4

The small world `expiry`, January 2028 and the year under rules version 4. The last two have the default term of 7 days and 10 approved purchases in 1,000 that are never cleared; `expiry` has 3 days and 200. *Expired* counts the approvals in that state at the end, *fees* the cents charged as late fees. These runs were not timed; they were made on the laptop that *Attack runs* names. No suite runs January or the year at version 4. `card-year compare --epochs all` held both runs without kills against the oracle: all 32 and all 367 savepoints and both output files were equal. `card-year check` found no violation in the last savepoint of the year.

| Date (UTC) | Revision | Build | Command | Records | Epochs | Expired | Fees | Digest |
|---|---|---|---|---|---|---|---|---|
| 2027-01-01 | 6420bf18a47e | release | `card-year run --world expiry` | 6924 | 71 | 174 | 44910 | `1ee4b27c60f50b1c0811bed04e5e153e68eca1b9886ed23a32be16599219aa6f` |
| 2027-01-01 | 6420bf18a47e | release | `card-year run --rules-version 4` | 82358 | 32 | 159 | 44964 | `677b638fb89717151533aa0cb660abf033e405ec077725ab2c86e9c7ff6a53ad` |
| 2027-01-01 | 6420bf18a47e | release | `card-year run --world year --rules-version 4` | 763908 | 367 | 2276 | 5266348 | `56155d4ac4f5a1b6741c44096edff9d16dcebbdf1557cc2af1d7f445eb0dd43a` |
| 2027-01-01 | 6420bf18a47e | release | `card-year run --world year --rules-version 4 --kill-seed 7` | 763908 | 367 | 2276 | 5266348 | `56155d4ac4f5a1b6741c44096edff9d16dcebbdf1557cc2af1d7f445eb0dd43a` |

### The look at every approval

At version 4 each settlement step that closes a day looks at every approval of every account, 2,048,000 of them over the year's 1,000 accounts. Version 3 has no such look. The table compares the steps of `year` at the two versions. The streams differ: at version 4 some purchases are never cleared, and the credit that an expiry frees is spent again.

**These are times of a laptop under load**, the one that *Attack runs* names, at the revision `6420bf18a47e` on 2027-01-01, with a one-minute load average between 4.1 and 6.0. They are not comparable with the measurements above, which were made on the reference machine at a load of at most about 1. Release build, files read and written, default topology, three runs of each version in turn.

`cargo test --release -p nc-gym-card --test proof-measure -- --ignored --exact scale_long_the_settlement_steps_of_the_year_are_timed_without_and_with_the_look_at_every_approval --nocapture`

Each step at midnight but the first, which stands at the start of the stream, closes a day, and no other step does. A settlement step runs from the call of the handler to its return, a commit from the call of the egress sync that opens it to the return of the sync that closes it. Each cell gives the three runs.

| Number, over one run of the year | Unit | Version 3 | Version 4 |
|---|---|---|---|
| median of the 367 steps at midnight | ms | 0.38, 0.39, 0.39 | 30.17, 30.34, 30.25 |
| longest of them | ms | 45.3, 47.4, 45.4 | 45.4, 45.6, 45.3 |
| their sum | s | 0.19, 0.19, 0.19 | 11.08, 11.01, 10.95 |
| median of the 8,418 other steps | ms | 0.28, 0.28, 0.29 | 0.29, 0.29, 0.29 |
| their sum | s | 2.45, 2.46, 2.47 | 2.52, 2.46, 2.46 |
| sum of the 367 commits | s | 72.7, 95.0, 78.0 | 72.4, 76.8, 90.0 |

So the look costs about 30 ms for each day closed, some 15 ns for each approval, and about 11 s over the year. The commit that follows such a step took about 200 to 260 ms on average, at either version. The steps off midnight cost the same at both versions. The longest step is the same at both as well. It fits the full scan that a process makes at its first TICK; which step it was is not recorded.

## Attack runs

A row names no machine. The rows of `92e99d80f76d` were made on the reference machine of the measurements above, under WSL2. The rows of `e95ce4820f36`, `2381b558f7d5`, `78397d16a144` and `6420bf18a47e` were made on a laptop: 12th Gen Intel(R) Core(TM) i7-1255U, 12 logical cores, 16049328 kB of memory, native Linux with kernel 7.0.0-56-generic, ext4, rustc 1.101.0 (4fe83d837 2026-12-22).

| Date (UTC) | Revision | Build | Command | Planned | Landed | Evaluated | Passed | Failed | Result |
|---|---|---|---|---|---|---|---|---|---|
| 2026-12-24 | 92e99d80f76d | release | `card-year attack kills --scale fast` | 184 | 184 | 995 | 12 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack barriers --scale fast` | 827 | 827 | 3687 | 415 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack sim --scale fast` | 323 | 323 | 1868 | 323 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack power --scale fast` | 5701 | 5701 | 22787 | 5701 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack matrix --scale fast` | - | - | 294 | 96 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack invariants --scale fast` | 25 | 25 | 4941 | 5 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack oracle --scale fast` | - | - | 155 | 48 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack determinism --scale fast` | - | - | 7 | 7 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack engine --scale fast` | 43 | 43 | 160 | 32 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack kills --scale release` | 2265 | 2265 | 12223 | 98 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack barriers --scale release` | 5495 | 5495 | 24582 | 2749 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack sim --scale release` | 1469 | 1469 | 8726 | 1469 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack power --scale release` | 11261 | 11261 | 45292 | 11261 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack matrix --scale release` | - | - | 1142 | 378 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack invariants --scale release` | 25 | 25 | 46185 | 51 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack oracle --scale release` | - | - | 202 | 95 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack determinism --scale release` | - | - | 8 | 8 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack engine --scale release` | 43 | 43 | 160 | 32 | 0 | pass |
| 2026-12-24 | 92e99d80f76d | release | `card-year attack kills --scale long` | 10667 | 10667 | 57094 | 421 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack kills --scale fast` | 184 | 184 | 995 | 12 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack barriers --scale fast` | 827 | 827 | 3687 | 415 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack sim --scale fast` | 323 | 323 | 1868 | 323 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack power --scale fast` | 5701 | 5701 | 22787 | 5701 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack errors --scale fast` | 5164 | 5164 | 25846 | 2597 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack matrix --scale fast` | - | - | 294 | 96 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack invariants --scale fast` | 25 | 25 | 4941 | 5 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack oracle --scale fast` | - | - | 155 | 48 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack determinism --scale fast` | - | - | 7 | 7 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack engine --scale fast` | 43 | 43 | 160 | 32 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack external --scale fast` | 40 | 40 | 101 | 4 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack kills --scale release` | 2265 | 2265 | 12223 | 98 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack barriers --scale release` | 5495 | 5495 | 24582 | 2749 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack sim --scale release` | 1469 | 1469 | 8726 | 1469 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack power --scale release` | 11261 | 11261 | 45292 | 11261 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack errors --scale release` | 20112 | 20112 | 100588 | 10073 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack matrix --scale release` | - | - | 1142 | 378 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack invariants --scale release` | 25 | 25 | 46185 | 51 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack oracle --scale release` | - | - | 208 | 101 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack determinism --scale release` | - | - | 8 | 8 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack engine --scale release` | 43 | 43 | 160 | 32 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack external --scale release` | 40 | 40 | 102 | 4 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack kills --scale long` | 10667 | 10667 | 57094 | 421 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack oracle --scale long` | - | - | 228 | 121 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack external --scale long` | 40 | 40 | 106 | 4 | 0 | pass |
| 2026-12-28 | e95ce4820f36 | release | `card-year attack mutants --scale release` | - | - | 55 | 52 | 0 | pass |
| 2026-12-29 | e95ce4820f36 | release | `card-year attack mutants --scale fast` | - | - | 55 | 52 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack kills --scale fast` | 184 | 184 | 991 | 12 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack barriers --scale fast` | 787 | 787 | 3510 | 395 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack sim --scale fast` | 323 | 323 | 1868 | 323 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack power --scale fast` | 5681 | 5681 | 22687 | 5681 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack errors --scale fast` | 5152 | 5152 | 25786 | 2591 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack matrix --scale fast` | - | - | 294 | 96 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack invariants --scale fast` | 25 | 25 | 4941 | 5 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack oracle --scale fast` | - | - | 155 | 48 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack determinism --scale fast` | - | - | 7 | 7 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack engine --scale fast` | 43 | 43 | 160 | 32 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack external --scale fast` | 40 | 40 | 93 | 4 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack kills --scale release` | 2265 | 2265 | 12221 | 98 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack barriers --scale release` | 5415 | 5415 | 24225 | 2709 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack sim --scale release` | 1465 | 1465 | 8702 | 1465 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack power --scale release` | 11221 | 11221 | 45092 | 11221 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack errors --scale release` | 20064 | 20064 | 100348 | 10049 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack matrix --scale release` | - | - | 1142 | 378 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack invariants --scale release` | 25 | 25 | 46185 | 51 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack oracle --scale release` | - | - | 208 | 101 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack determinism --scale release` | - | - | 8 | 8 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack engine --scale release` | 43 | 43 | 160 | 32 | 0 | pass |
| 2026-12-29 | 2381b558f7d5 | release | `card-year attack external --scale release` | 40 | 40 | 96 | 4 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack kills --scale fast` | 190 | 190 | 1035 | 14 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack barriers --scale fast` | 787 | 787 | 3510 | 395 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack sim --scale fast` | 323 | 323 | 1868 | 323 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack power --scale fast` | 5681 | 5681 | 22687 | 5681 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack errors --scale fast` | 5152 | 5152 | 25786 | 2591 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack matrix --scale fast` | - | - | 294 | 96 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack invariants --scale fast` | 25 | 25 | 26089 | 7 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack oracle --scale fast` | - | - | 373 | 98 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack determinism --scale fast` | - | - | 7 | 7 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack engine --scale fast` | 43 | 43 | 160 | 32 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack external --scale fast` | 40 | 40 | 109 | 4 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack kills --scale release` | 2271 | 2271 | 12265 | 100 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack barriers --scale release` | 5415 | 5415 | 24225 | 2709 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack sim --scale release` | 1465 | 1465 | 8702 | 1465 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack power --scale release` | 11221 | 11221 | 45092 | 11221 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack errors --scale release` | 20064 | 20064 | 100348 | 10049 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack matrix --scale release` | - | - | 1332 | 441 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack invariants --scale release` | 25 | 25 | 67333 | 53 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack oracle --scale release` | - | - | 426 | 151 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack determinism --scale release` | - | - | 9 | 9 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack engine --scale release` | 43 | 43 | 160 | 32 | 0 | pass |
| 2026-12-31 | 78397d16a144 | release | `card-year attack external --scale release` | 40 | 40 | 107 | 4 | 0 | pass |
| 2027-01-01 | 6420bf18a47e | release | `card-year attack kills --scale release` | 2354 | 2354 | 12757 | 106 | 0 | pass |
| 2027-01-01 | 6420bf18a47e | release | `card-year attack matrix --scale release` | - | - | 1522 | 504 | 0 | pass |
| 2027-01-01 | 6420bf18a47e | release | `card-year attack determinism --scale release` | - | - | 10 | 10 | 0 | pass |
| 2027-01-01 | 6420bf18a47e | release | `card-year attack oracle --scale release` | - | - | 599 | 189 | 0 | pass |
| 2027-01-01 | 6420bf18a47e | release | `card-year attack invariants --scale release` | 25 | 25 | 77365 | 56 | 0 | pass |
