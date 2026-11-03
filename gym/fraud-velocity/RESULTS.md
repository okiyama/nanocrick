# fraud-velocity — Results

Written by `fraud-bench --results` (`fraud-velocity-design.md` §1.1). Measurements, not requirements.

## Platform

- **Platform**: WSL2 (kernel 6.18.54.1-microsoft-standard-WSL2)
- **Host**: 12th Gen Intel(R) Core(TM) i5-12600K, WSL2 (kernel 6.18.54.1-microsoft-standard-WSL2)
- **CPU (detected)**: 12th Gen Intel(R) Core(TM) i5-12600K
- **Memory visible to the OS**: 16254860 kB
- **Source revision**: `6d070c3`; `nc-rust` release build
- **Load average** (`/proc/loadavg`): `2.22 3.10 3.28 1/454 949529` at start, `2.06 1.83 1.82 1/445 958667` at end
- **Results directory**: `/home/julian/projects/nanocrick-main/gym/fraud-velocity/target/bench` (filesystem `ext4`, from `/proc/mounts`)
- **Page cache**: not controlled; each fixture is generated, or read by the untimed baseline run, immediately before its timed runs

## Fixture and method

- `nc-datagen` with the `G1` seed `0x4E41_4E4F_4352_4B01`, `poison_every = 997`, CRC on; 10000000 positions, `slot_count = 1000000`, `barrier_every = 250000` (1280000128 bytes per fixture)
- Chain `fraud.spend,fraud.velocity,fraud.geo`, profile `account`, layout `fraud_auth`, default `--batch 4096 --ring 1024`, `--verify-ownership` omitted
- 3 timed runs per cell, each in fresh sink and savepoint files, each verified against the baseline digests before its time is kept
- Time: wall clock from spawning `run` to its exit; throughput: `records_in` of the stop line (every consumed record, control records included) / time

## Throughput (median of runs)

| Distribution | Runtime | Partition | Runs | Median wall (s) | Median throughput (M records/s) | Min–max (M records/s) |
|---|---|---|---|---|---|---|
| uniform | nc-rust-native | 3 | 3 | 10.887 | 0.92 | 0.89–1.13 |
| uniform | nc-rust-native | 2,1 | 3 | 11.151 | 0.90 | 0.87–1.02 |
| uniform | nc-rust-native | 1,1,1 | 3 | 9.979 | 1.00 | 0.94–1.02 |
| uniform | nc-rust-c-ffi | 3 | 3 | 9.064 | 1.10 | 1.08–1.11 |
| uniform | nc-rust-c-ffi | 2,1 | 3 | 11.122 | 0.90 | 0.80–1.00 |
| uniform | nc-rust-c-ffi | 1,1,1 | 3 | 9.723 | 1.03 | 0.92–1.05 |
| uniform | nc-go | 3 | 3 | 6.968 | 1.44 | 1.42–1.44 |
| uniform | nc-go | 2,1 | 3 | 7.788 | 1.28 | 1.26–1.30 |
| uniform | nc-go | 1,1,1 | 3 | 8.470 | 1.18 | 1.02–1.27 |
| uniform | nc-elixir | 3 | 3 | 82.608 | 0.12 | 0.12–0.12 |
| uniform | nc-elixir | 2,1 | 3 | 74.416 | 0.13 | 0.13–0.13 |
| uniform | nc-elixir | 1,1,1 | 3 | 70.726 | 0.14 | 0.14–0.14 |
| zipf | nc-rust-native | 3 | 3 | 11.118 | 0.90 | 0.85–0.93 |
| zipf | nc-rust-native | 2,1 | 3 | 10.027 | 1.00 | 0.97–1.19 |
| zipf | nc-rust-native | 1,1,1 | 3 | 10.035 | 1.00 | 0.97–1.18 |
| zipf | nc-rust-c-ffi | 3 | 3 | 10.240 | 0.98 | 0.88–1.02 |
| zipf | nc-rust-c-ffi | 2,1 | 3 | 8.748 | 1.14 | 1.04–1.17 |
| zipf | nc-rust-c-ffi | 1,1,1 | 3 | 9.931 | 1.01 | 0.96–1.15 |
| zipf | nc-go | 3 | 3 | 6.423 | 1.56 | 1.38–1.56 |
| zipf | nc-go | 2,1 | 3 | 8.764 | 1.14 | 0.86–1.34 |
| zipf | nc-go | 1,1,1 | 3 | 8.102 | 1.23 | 1.01–1.31 |
| zipf | nc-elixir | 3 | 3 | 89.807 | 0.11 | 0.11–0.11 |
| zipf | nc-elixir | 2,1 | 3 | 78.446 | 0.13 | 0.13–0.13 |
| zipf | nc-elixir | 1,1,1 | 3 | 71.246 | 0.14 | 0.14–0.14 |

## Baseline digests (`nc-rust --operator-impl native --partition 3`)

| Distribution | `egress.bin` SHA-256 | `dlq.bin` SHA-256 | `savepoint export` SHA-256 |
|---|---|---|---|
| uniform | `0dcc7705dc8025fa91b98d090471ba37521e864180e53ed9e796e080d030050e` | `8cca9f247159a5c138d2f0c62636d03a1ec19c2e60e724c019de94e1f087207f` | `2b48f16108fb0e7801fbe9a39719f180f2db933ba70a3f0aee73df0a0d2814aa` |
| zipf | `96afd1133cd2fb20a7333facfa0af3b53ddf4304f4a29213ed421884dc134658` | `d4259ecaa904ea63454904a06d845b53197b308e292b470c1d6c7bc2550af3f1` | `7a736ed046180dd4cbdde5cf9fbcf0ee682e6c52f54d781d2eca8c034f638e36` |

## Verdict

`PASS: 24 cells, 24 run, 24 passed, 0 failed, 0 unavailable; wall 1989.8 s`
