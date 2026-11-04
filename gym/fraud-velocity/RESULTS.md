# fraud-velocity — Results

Written by `fraud-bench --results` (`fraud-velocity-design.md` §1.1). Measurements, not requirements.

## Platform

- **Platform**: WSL2 (kernel 6.18.54.1-microsoft-standard-WSL2)
- **Host**: 12th Gen Intel(R) Core(TM) i5-12600K, WSL2 (kernel 6.18.54.1-microsoft-standard-WSL2)
- **CPU (detected)**: 12th Gen Intel(R) Core(TM) i5-12600K
- **Memory visible to the OS**: 16254864 kB
- **Source revision**: `778a046`; `nc-rust` release build
- **Load average** (`/proc/loadavg`): `6.14 12.94 14.33 1/426 2561733` at start, `20.58 12.66 7.52 3/401 3445231` at end
- **Clock**: every duration is read from `CLOCK_MONOTONIC_RAW`; the kernel's `adjtimex` tick was 11000 when this file was written (10000 is the nominal rate, and at 11000 `CLOCK_MONOTONIC` runs 10% fast)
- **Timing discipline**: an exclusive `flock` on `/home/julian/.bench.lock` held around each timed run; each timed run started at a 1-minute load average below 4; highest 1-minute load average at the start of a timed run: 3.85
- **Harness build**: `fraud-bench` release build
- **Results directory**: `/home/julian/projects/nanocrick-perf/gym/fraud-velocity/target/bench` (filesystem `ext4`, from `/proc/mounts`)
- **Page cache**: not controlled; each fixture is generated, or read by the untimed baseline run, immediately before its timed runs

## Fixture and method

- `nc-datagen` with the `G1` seed `0x4E41_4E4F_4352_4B01`, `poison_every = 997`, CRC on; 10000000 positions, `slot_count = 1000000`, `barrier_every = 250000` (1280000128 bytes per fixture)
- Chain `fraud.spend,fraud.velocity,fraud.geo`, profile `account`, layout `fraud_auth`, default `--batch 4096 --ring 1024`, `--verify-ownership` omitted
- 3 timed runs per cell, each in fresh sink and savepoint files, each verified against the baseline digests before its time is kept
- Time: `CLOCK_MONOTONIC_RAW` from spawning `run` to its exit; throughput: `records_in` of the stop line (every consumed record, control records included) / time
- Each runtime writes its savepoint commits with its own system calls (`state-design.md` §5, Reference runtimes), so an end-to-end difference between runtimes is the I/O pattern as well as the language; the in-memory section below compares the runtimes without file I/O

## Throughput (median of runs)

| Distribution | Runtime | Partition | Runs | Median wall (s) | Median throughput (M records/s) | Min–max (M records/s) |
|---|---|---|---|---|---|---|
| uniform | nc-rust-native | 3 | 3 | 3.280 | 3.05 | 3.03–3.05 |
| uniform | nc-rust-native | 2,1 | 3 | 4.200 | 2.38 | 2.38–2.49 |
| uniform | nc-rust-native | 1,1,1 | 3 | 3.827 | 2.61 | 2.59–2.63 |
| uniform | nc-rust-c-ffi | 3 | 3 | 2.843 | 3.52 | 3.44–3.53 |
| uniform | nc-rust-c-ffi | 2,1 | 3 | 3.946 | 2.53 | 2.53–2.67 |
| uniform | nc-rust-c-ffi | 1,1,1 | 3 | 4.098 | 2.44 | 1.47–2.80 |
| uniform | nc-go | 3 | 3 | 7.655 | 1.31 | 1.18–1.56 |
| uniform | nc-go | 2,1 | 3 | 7.401 | 1.35 | 1.05–1.37 |
| uniform | nc-go | 1,1,1 | 3 | 6.822 | 1.47 | 0.96–1.49 |
| uniform | nc-elixir | 3 | 3 | 77.028 | 0.13 | 0.12–0.13 |
| uniform | nc-elixir | 2,1 | 3 | 68.233 | 0.15 | 0.15–0.15 |
| uniform | nc-elixir | 1,1,1 | 3 | 65.975 | 0.15 | 0.15–0.15 |
| zipf | nc-rust-native | 3 | 3 | 6.504 | 1.54 | 1.21–1.85 |
| zipf | nc-rust-native | 2,1 | 3 | 7.682 | 1.30 | 1.24–1.33 |
| zipf | nc-rust-native | 1,1,1 | 3 | 5.193 | 1.93 | 1.39–2.02 |
| zipf | nc-rust-c-ffi | 3 | 3 | 7.158 | 1.40 | 1.38–1.56 |
| zipf | nc-rust-c-ffi | 2,1 | 3 | 6.572 | 1.52 | 1.24–1.54 |
| zipf | nc-rust-c-ffi | 1,1,1 | 3 | 6.168 | 1.62 | 1.10–1.74 |
| zipf | nc-go | 3 | 3 | 8.043 | 1.24 | 0.87–1.26 |
| zipf | nc-go | 2,1 | 3 | 8.550 | 1.17 | 1.13–1.19 |
| zipf | nc-go | 1,1,1 | 3 | 8.054 | 1.24 | 1.21–1.26 |
| zipf | nc-elixir | 3 | 3 | 82.688 | 0.12 | 0.12–0.12 |
| zipf | nc-elixir | 2,1 | 3 | 73.110 | 0.14 | 0.11–0.14 |
| zipf | nc-elixir | 1,1,1 | 3 | 81.404 | 0.12 | 0.07–0.15 |

## Where the time goes (`nc-rust --operator-impl native --partition 3`)

Phase timers of `runtime-design.md` §5.1 (`NC_PHASE_TIMERS=1`), from separate runs of the baseline cell, each verified against the baseline digests. A phase's value is its median over the runs, in nanoseconds per consumed record; partition `3` runs every phase on one thread, so the phases add up to the run except start-up (allocating and zeroing the state table, opening the savepoint pair) and exit. nc-rust reads the phase timers from `CLOCK_MONOTONIC`, converted here to `CLOCK_MONOTONIC_RAW` by the ratio of the two clocks over the run.

| Phase | uniform (ns/record) | uniform (share) | zipf (ns/record) | zipf (share) |
|---|---|---|---|---|
| read | 9.0 | 2.8% | 10.4 | 1.9% |
| validate | 24.1 | 7.4% | 26.9 | 4.8% |
| operators | 94.5 | 29.1% | 97.2 | 17.5% |
| ring_send | 0.0 | 0.0% | 0.0 | 0.0% |
| ring_recv | 0.0 | 0.0% | 0.0 | 0.0% |
| ack_wait | 0.0 | 0.0% | 0.0 | 0.0% |
| terminal | 4.5 | 1.4% | 21.7 | 3.9% |
| sink_write | 4.0 | 1.2% | 26.2 | 4.7% |
| sink_sync | 21.5 | 6.6% | 91.7 | 16.5% |
| commit_merge | 0.0 | 0.0% | 0.0 | 0.0% |
| commit_hash | 112.0 | 34.4% | 115.5 | 20.8% |
| commit_write | 32.9 | 10.1% | 34.6 | 6.2% |
| commit_sync | 19.8 | 6.1% | 131.2 | 23.6% |
| start-up and exit | 2.7 | 0.8% | 2.7 | 0.5% |
| **run (wall)** | **325.1** | 100% | **554.9** | 100% |

## In-memory hot path (no file I/O)

The pipeline of each runtime over records held in memory, with sinks that only count and no CHECKPOINT, so a run reads no file, writes no file and commits nothing (`fraud-velocity-design.md` §1.2): host validation, the operator chain, the stage rings and the terminal stage's egress and DLQ forms. Fraud streams: the fixtures above (10000000 positions, `slot_count = 1000000`) without their CHECKPOINT records; tally stream: the data records of `A1` repeated to at least 10000000 records over its 2000 slots (an application layout and profile, which nc-go does not implement). Time: `CLOCK_MONOTONIC_RAW` around one whole run, start-up included; ns/record = time / `records_in`. nc-rust runs inside `fraud-bench`, nc-go in `BenchmarkHotPath` (`go test -bench`), each with `--batch 4096 --ring 1024`. `nc-rust-native` runs the Rust reference operators through the library's default per-record `apply`, `nc-rust-c-ffi` the C reference operators' `apply_batch`, and nc-go's reference operators implement `ApplyBatch` themselves. Every cell of a stream reported the same counters.

- **Load average**: `6.14 12.94 14.33 1/426 2561819` at start, `3.39 5.85 7.67 1/419 2573538` at end
- **Clock drift over the section**: `CLOCK_MONOTONIC` advanced 1.1000× as fast as `CLOCK_MONOTONIC_RAW`
- **Toolchains**: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `go version go1.27.3 linux/amd64`

| Chain | Stream | Runtime | Partition | Runs | Median (ns/record) | Min–max (ns/record) | Median (M records/s) |
|---|---|---|---|---|---|---|---|
| fraud | uniform | nc-rust-native | 3 | 3 | 114.5 | 113.2–115.8 | 8.73 |
| fraud | uniform | nc-rust-native | 2,1 | 3 | 169.3 | 166.3–176.3 | 5.91 |
| fraud | uniform | nc-rust-native | 1,1,1 | 3 | 149.5 | 145.9–150.8 | 6.69 |
| fraud | uniform | nc-rust-c-ffi | 3 | 3 | 83.7 | 81.0–86.5 | 11.94 |
| fraud | uniform | nc-rust-c-ffi | 2,1 | 3 | 135.9 | 134.6–143.8 | 7.36 |
| fraud | uniform | nc-rust-c-ffi | 1,1,1 | 3 | 146.1 | 144.0–147.2 | 6.84 |
| fraud | uniform | nc-go | 3 | 3 | 91.5 | 91.5–92.3 | 10.93 |
| fraud | uniform | nc-go | 2,1 | 3 | 165.0 | 164.5–168.5 | 6.06 |
| fraud | uniform | nc-go | 1,1,1 | 3 | 200.7 | 200.1–201.8 | 4.98 |
| fraud | zipf | nc-rust-native | 3 | 3 | 128.7 | 128.4–132.4 | 7.77 |
| fraud | zipf | nc-rust-native | 2,1 | 3 | 171.1 | 169.9–174.3 | 5.84 |
| fraud | zipf | nc-rust-native | 1,1,1 | 3 | 149.3 | 144.8–153.4 | 6.70 |
| fraud | zipf | nc-rust-c-ffi | 3 | 3 | 106.3 | 104.6–108.2 | 9.41 |
| fraud | zipf | nc-rust-c-ffi | 2,1 | 3 | 137.5 | 135.5–147.6 | 7.27 |
| fraud | zipf | nc-rust-c-ffi | 1,1,1 | 3 | 134.3 | 132.7–142.3 | 7.45 |
| fraud | zipf | nc-go | 3 | 3 | 129.6 | 128.6–131.2 | 7.72 |
| fraud | zipf | nc-go | 2,1 | 3 | 190.8 | 190.4–193.8 | 5.24 |
| fraud | zipf | nc-go | 1,1,1 | 3 | 217.1 | 212.7–218.0 | 4.61 |
| tally | a1x | nc-rust-native | 2 | 3 | 71.9 | 71.5–73.7 | 13.90 |
| tally | a1x | nc-rust-native | 1,1 | 3 | 126.1 | 117.4–155.1 | 7.93 |
| tally | a1x | nc-rust-c-ffi | 2 | 3 | 67.9 | 67.2–70.3 | 14.73 |
| tally | a1x | nc-rust-c-ffi | 1,1 | 3 | 126.8 | 115.9–141.6 | 7.89 |

## Baseline digests (`nc-rust --operator-impl native --partition 3`)

| Distribution | `egress.bin` SHA-256 | `dlq.bin` SHA-256 | `savepoint export` SHA-256 |
|---|---|---|---|
| uniform | `0dcc7705dc8025fa91b98d090471ba37521e864180e53ed9e796e080d030050e` | `8cca9f247159a5c138d2f0c62636d03a1ec19c2e60e724c019de94e1f087207f` | `2b48f16108fb0e7801fbe9a39719f180f2db933ba70a3f0aee73df0a0d2814aa` |
| zipf | `96afd1133cd2fb20a7333facfa0af3b53ddf4304f4a29213ed421884dc134658` | `d4259ecaa904ea63454904a06d845b53197b308e292b470c1d6c7bc2550af3f1` | `7a736ed046180dd4cbdde5cf9fbcf0ee682e6c52f54d781d2eca8c034f638e36` |

## Verdict

`PASS: 24 cells, 24 run, 24 passed, 0 failed, 0 unavailable; wall 8329.1 s`
