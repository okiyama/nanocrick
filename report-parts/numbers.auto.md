
## 5. Numbers

All of it is in `gym/card-year/RESULTS.md`, written by `bash gym/card-year/rerun.sh` (January) and
`bash gym/card-year/rerun.sh --world year --runs 1`, which rebuild the release binary from the committed tree first.
Platform: WSL2, kernel 6.18.58.1-microsoft-standard-WSL2, 12th Gen Intel(R) Core(TM) i5-12600K, 16 logical cores, ext4, release build, revision `92e99d80f76d`, compiled into the program measured.
Nothing else of mine was running: a timed run starts only when the one-minute load average is at most 1.00
(the year: 1.00); the highest load seen was 1.00 at the ends of timed runs for January and 1.97 at the ends of timed runs for the year. Every timed run
reproduced its digest. Durations are read from the one clock of this machine that keeps the host's time (section 7).

| | January 2028, median of 3 runs (lowest to highest) | The year 2028, 1 run |
|---|---|---|
| Authorizations per second, whole process with files | 33,405 (29,262 to 33,932) | 4,304 |
| Records per second | 90,862 (79,593 to 92,295) | 13,044 |
| Wall time of the run | 902.0 ms (888.0 ms to 1.03 s) | 58.73 s |
| Issuer decision in memory, median | 0.2 µs | 0.2 µs |
| Issuer decision in memory, 99th percentile | 0.3 µs (0.3 µs to 0.4 µs) | 1.3 µs |
| Issuer decision in memory, 99.9th percentile | 1.1 µs (0.8 µs to 1.2 µs) | 5.0 µs |
| Request read to answer written, batch of one, median | 1.0 µs (0.9 µs to 1.0 µs) | 2.3 µs |
| The same, 99th percentile | 8.2 µs (8.2 µs to 11.0 µs) | 21.2 µs |
| The same, 99.9th percentile | 118.2 µs (115.0 µs to 119.4 µs) | 53.7 µs |
| The same, slowest | 204.7 µs (157.3 µs to 212.4 µs) | 380.7 µs |
| Request read to answer written, default batch, median | 21.3 ms (21.2 ms to 21.5 ms) | 169.5 ms |
| The same, 99th percentile | 48.3 ms (48.1 ms to 50.2 ms) | 430.7 ms |
| Pause for one savepoint, median | 17.6 ms (17.5 ms to 17.7 ms) | 162.9 ms |
| Pause for one savepoint, longest | 22.5 ms (22.3 ms to 31.0 ms) | 696.3 ms |
| One settlement step, median | 144.6 µs (144.5 µs to 144.6 µs) | 287.7 µs |
| One settlement step, longest | 3.1 ms (3.1 ms to 3.2 ms) | 30.8 ms |
| Restart after a kill: to the first record read | 47.1 ms (44.3 ms to 48.4 ms) | 346.7 ms |
| Restart after a kill: back at the record of the kill | 56.0 ms (52.2 ms to 57.8 ms) | 377.4 ms |
| CPU time per 1,000 authorizations, user | 17 ms (15 ms to 19 ms) | 133 ms |
| CPU time per 1,000 authorizations, system | 7 ms (6 ms to 10 ms) | 50 ms |

DERIVED (for the prose; delete this block):
- January: wall 0.9 s; commits x median 0.6 s (62 %); settlement steps x median 0.1 s (12 %)
- year: wall 58.7 s; commits x median 59.8 s (102 %); settlement steps x median 2.6 s (4 %)
- CPU per 1,000 authorizations: January 24 ms, year 184 ms
- at $0.05 per vCPU-hour: January $0.000000327, year $0.000002551 per 1,000; $2 is 6,111,276 x and 784,083 x that
- streams: `slice`: 30131 authorizations, approved and declined, in 81955 records | `year`: 252812 authorizations, approved and declined, in 766032 records
- digests: `fd486ba3d5e1e12f6c7 | `4f32e07e6f866edc9e0
