# fraud-velocity — Results

Written by `fraud-bench --results` (`fraud-velocity-design.md` §1.1). Measurements, not requirements.

## Platform

- **Platform**: WSL2 (kernel 6.18.58.1-microsoft-standard-WSL2)
- **Host**: 12th Gen Intel(R) Core(TM) i5-12600K, WSL2 (kernel 6.18.58.1-microsoft-standard-WSL2)
- **CPU (detected)**: 12th Gen Intel(R) Core(TM) i5-12600K
- **Memory visible to the OS**: 27707256 kB
- **Source revision**: `5a81103`; `nc-rust` release build
- **Load average** (`/proc/loadavg`): `2.97 2.23 1.79 1/365 121766` at start, `1.64 1.75 1.71 1/343 138565` at end
- **Clock**: every duration is read from `CLOCK_MONOTONIC_RAW`; the kernel's `adjtimex` tick was 10836 when this file was written (10000 is the nominal rate, and at 11000 `CLOCK_MONOTONIC` runs 10% fast)
- **Timing discipline**: an exclusive `flock` on `/home/julian/.bench.lock` held around each timed run; each timed run started at a 1-minute load average below 4; highest 1-minute load average at the start of a timed run: 2.97
- **Harness build**: `fraud-bench` release build
- **Results directory**: `/home/julian/projects/nanocrick-main/gym/fraud-velocity/target/bench` (filesystem `ext4`, from `/proc/mounts`)
- **Page cache**: not controlled; each fixture is generated, or read by the untimed baseline run, immediately before its timed runs

## Fixture and method

- `nc-datagen` with the `G1` seed `0x4E41_4E4F_4352_4B01`, `poison_every = 997`, CRC on; 10000000 positions, `slot_count = 1000000`, `barrier_every = 250000` (1280000128 bytes per fixture)
- Chain `fraud.spend,fraud.velocity,fraud.geo`, profile `account`, layout `fraud_auth`, default `--batch 4096 --ring 1024`, `--verify-ownership` omitted
- 3 timed runs per cell, each in fresh sink and savepoint files, each verified against the baseline digests before its time is kept
- Time: `CLOCK_MONOTONIC_RAW` from spawning `run` to its exit; throughput: `records_in` of the stop line (every consumed record, control records included) / time
- `nc-rust-native` runs the Rust reference operators, `nc-rust-c-ffi` the statically linked C reference operators (`conformance/operators/`); both use the same host, rings and savepoint writer

## Throughput (median of runs)

| Distribution | Runtime | Partition | Runs | Median wall (s) | Median throughput (M records/s) | Min–max (M records/s) |
|---|---|---|---|---|---|---|
| uniform | nc-rust-native | 3 | 3 | 6.443 | 1.55 | 1.55–1.56 |
| uniform | nc-rust-native | 2,1 | 3 | 5.566 | 1.80 | 1.67–2.21 |
| uniform | nc-rust-native | 1,1,1 | 3 | 5.191 | 1.93 | 1.74–1.98 |
| uniform | nc-rust-c-ffi | 3 | 3 | 3.676 | 2.72 | 1.68–3.00 |
| uniform | nc-rust-c-ffi | 2,1 | 3 | 5.064 | 1.97 | 1.96–2.10 |
| uniform | nc-rust-c-ffi | 1,1,1 | 3 | 4.743 | 2.11 | 2.04–2.60 |
| zipf | nc-rust-native | 3 | 3 | 4.406 | 2.27 | 1.70–2.53 |
| zipf | nc-rust-native | 2,1 | 3 | 5.999 | 1.67 | 1.42–2.21 |
| zipf | nc-rust-native | 1,1,1 | 3 | 7.216 | 1.39 | 1.35–1.41 |
| zipf | nc-rust-c-ffi | 3 | 3 | 7.327 | 1.36 | 1.36–1.46 |
| zipf | nc-rust-c-ffi | 2,1 | 3 | 7.512 | 1.33 | 1.24–1.40 |
| zipf | nc-rust-c-ffi | 1,1,1 | 3 | 7.992 | 1.25 | 1.22–1.36 |

## Where the time goes (`nc-rust --operator-impl native --partition 3`)

Phase timers of `runtime-design.md` §5.1 (`NC_PHASE_TIMERS=1`), from separate runs of the baseline cell, each verified against the baseline digests. A phase's value is its median over the runs, in nanoseconds per consumed record; partition `3` runs every phase on one thread, so the phases add up to the run except start-up (allocating and zeroing the state table, opening the savepoint pair) and exit. nc-rust reads the phase timers from `CLOCK_MONOTONIC`, converted here to `CLOCK_MONOTONIC_RAW` by the ratio of the two clocks over the run.

| Phase | uniform (ns/record) | uniform (share) | zipf (ns/record) | zipf (share) |
|---|---|---|---|---|
| read | 10.5 | 2.4% | 11.0 | 2.4% |
| validate | 27.4 | 6.4% | 27.6 | 6.1% |
| operators | 101.2 | 23.7% | 102.8 | 22.9% |
| ring_send | 0.0 | 0.0% | 0.0 | 0.0% |
| ring_recv | 0.0 | 0.0% | 0.0 | 0.0% |
| ack_wait | 0.0 | 0.0% | 0.0 | 0.0% |
| terminal | 4.7 | 1.1% | 21.6 | 4.8% |
| sink_write | 5.4 | 1.3% | 34.0 | 7.6% |
| sink_sync | 26.5 | 6.2% | 39.8 | 8.8% |
| commit_merge | 0.0 | 0.0% | 0.0 | 0.0% |
| commit_hash | 25.8 | 6.0% | 24.2 | 5.4% |
| commit_write | 35.2 | 8.2% | 36.9 | 8.2% |
| commit_sync | 192.5 | 45.0% | 151.0 | 33.6% |
| restore | 0.5 | 0.1% | 0.5 | 0.1% |
| start-up and exit | 2.3 | 0.5% | 2.3 | 0.5% |
| **run (wall)** | **427.7** | 100% | **449.7** | 100% |

## In-memory hot path (no file I/O)

The pipeline over records held in memory, with sinks that only count and no CHECKPOINT, so a run reads no file, writes no file and commits nothing (`fraud-velocity-design.md` §1.2): host validation, the operator chain, the stage rings and the terminal stage's egress and DLQ forms. Fraud streams: the fixtures above (10000000 positions, `slot_count = 1000000`) without their CHECKPOINT records; tally stream: the data records of `A1` repeated to at least 10000000 records over its 2000 slots (an application layout and profile). Time: `CLOCK_MONOTONIC_RAW` around one whole run, start-up included; ns/record = time / `records_in`. Each run builds a `nc_core::pipeline::Pipeline` inside `fraud-bench` with `--batch 4096 --ring 1024`. `nc-rust-native` runs the Rust reference operators through the library's default per-record `apply`, `nc-rust-c-ffi` the C reference operators' `apply_batch`. Every cell of a stream reported the same counters.

- **Load average**: `2.97 2.23 1.79 1/365 121766` at start, `1.89 2.06 1.76 1/361 121912` at end
- **Clock drift over the section**: `CLOCK_MONOTONIC` advanced 1.0843× as fast as `CLOCK_MONOTONIC_RAW`
- **Toolchains**: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`

| Chain | Stream | Runtime | Partition | Runs | Median (ns/record) | Min–max (ns/record) | Median (M records/s) |
|---|---|---|---|---|---|---|---|
| fraud | uniform | nc-rust-native | 3 | 3 | 127.1 | 126.4–128.3 | 7.86 |
| fraud | uniform | nc-rust-native | 2,1 | 3 | 189.3 | 179.2–193.5 | 5.28 |
| fraud | uniform | nc-rust-native | 1,1,1 | 3 | 164.2 | 161.8–165.0 | 6.09 |
| fraud | uniform | nc-rust-c-ffi | 3 | 3 | 94.2 | 93.8–94.8 | 10.62 |
| fraud | uniform | nc-rust-c-ffi | 2,1 | 3 | 151.8 | 151.5–155.5 | 6.59 |
| fraud | uniform | nc-rust-c-ffi | 1,1,1 | 3 | 151.2 | 149.3–155.3 | 6.61 |
| fraud | zipf | nc-rust-native | 3 | 3 | 138.5 | 137.5–142.0 | 7.22 |
| fraud | zipf | nc-rust-native | 2,1 | 3 | 176.9 | 174.1–181.9 | 5.65 |
| fraud | zipf | nc-rust-native | 1,1,1 | 3 | 156.7 | 155.0–157.4 | 6.38 |
| fraud | zipf | nc-rust-c-ffi | 3 | 3 | 110.0 | 108.2–112.6 | 9.09 |
| fraud | zipf | nc-rust-c-ffi | 2,1 | 3 | 149.3 | 149.0–156.6 | 6.70 |
| fraud | zipf | nc-rust-c-ffi | 1,1,1 | 3 | 144.9 | 143.8–147.7 | 6.90 |
| tally | a1x | nc-rust-native | 2 | 3 | 78.4 | 77.5–78.7 | 12.75 |
| tally | a1x | nc-rust-native | 1,1 | 3 | 132.0 | 127.3–133.6 | 7.58 |
| tally | a1x | nc-rust-c-ffi | 2 | 3 | 70.1 | 68.5–70.6 | 14.26 |
| tally | a1x | nc-rust-c-ffi | 1,1 | 3 | 130.8 | 130.4–139.0 | 7.65 |

## Topological upgrade (`--upgrade`)

`fraud-velocity-design.md` §1.3. Per distribution, `nc-rust --operator-impl native --partition 3 --stop-at-epoch E` over the fixture above stops after committing epoch `E` (the upgrade base); each timed run copies the upgrade base into a fresh directory and restarts from it in a new `fraud-bench` child process with the native operators, to the end of the fixture, with `NC_PHASE_TIMERS=1`. `3 → 1,1,1` restores the reference chain into three stages and must reproduce the upgrade baseline's egress, DLQ and export digests; `3 → 1,1,2 + fraud.slack` restores `fraud.spend,fraud.velocity,fraud.slack,fraud.geo` (`fraud.slack` owning slot bytes `40..47`) and must leave every slot's bytes `0..39,48..63` equal to the baseline export and its bytes `40..47` equal to a fresh four-operator run over the records after epoch `E`. **Resume time**: `CLOCK_MONOTONIC_RAW` from just before spawning the child (lock held, load checked) to the child's reading at the first call of the chain's index-0 operator after the restore, so it includes process start, the state-table allocation and the restore. **Restore validation**: the child's `restore` phase (selection, full verification of both savepoint files, loading the selected image), converted from `CLOCK_MONOTONIC` to `CLOCK_MONOTONIC_RAW` by the ratio of the two clocks over the child's run. The restore runs read a copy of the upgrade base the harness has just written, so they measure a warm page cache. Platform: as declared above.

| Distribution | Variant | E | Runs | Median resume (ms) | Min resume (ms) | Max resume (ms) | Median restore validation (ms) | Check |
|---|---|---|---|---|---|---|---|---|
| uniform | 3 → 1,1,1 | 20 | 3 | 90.690 | 80.771 | 97.754 | 72.7609 | digests equal |
| uniform | 3 → 1,1,2 + fraud.slack | 20 | 3 | 73.492 | 72.828 | 82.093 | 55.8175 | slots 0..39,48..63 equal baseline; 40..47 equal slack reference |
| zipf | 3 → 1,1,1 | 20 | 3 | 88.202 | 77.639 | 89.133 | 65.6639 | digests equal |
| zipf | 3 → 1,1,2 + fraud.slack | 20 | 3 | 76.629 | 74.765 | 79.090 | 58.4630 | slots 0..39,48..63 equal baseline; 40..47 equal slack reference |

## Baseline digests (`nc-rust --operator-impl native --partition 3`)

| Distribution | `egress.bin` SHA-256 | `dlq.bin` SHA-256 | `savepoint export` SHA-256 |
|---|---|---|---|
| uniform | `0dcc7705dc8025fa91b98d090471ba37521e864180e53ed9e796e080d030050e` | `8cca9f247159a5c138d2f0c62636d03a1ec19c2e60e724c019de94e1f087207f` | `2b48f16108fb0e7801fbe9a39719f180f2db933ba70a3f0aee73df0a0d2814aa` |
| zipf | `96afd1133cd2fb20a7333facfa0af3b53ddf4304f4a29213ed421884dc134658` | `d4259ecaa904ea63454904a06d845b53197b308e292b470c1d6c7bc2550af3f1` | `7a736ed046180dd4cbdde5cf9fbcf0ee682e6c52f54d781d2eca8c034f638e36` |

## Verdict

`PASS: 16 cells, 16 run, 16 passed, 0 failed, 0 unavailable; wall 441.1 s`
