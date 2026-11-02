# fraud-velocity — Results

Written by `fraud-bench --results` (`fraud-velocity-design.md` §1.1). Measurements, not requirements.

## Platform

- **Platform**: WSL2 (kernel 6.18.54.1-microsoft-standard-WSL2) on the i5-12600K / RTX 3080 reference box
- **CPU (detected)**: 12th Gen Intel(R) Core(TM) i5-12600K
- **Memory visible to the OS**: 16254876 kB
- **Source revision**: `68127a9`; `nc-rust` release build
- **Load average** (`/proc/loadavg`): `10.39 5.07 12.40 12/876 2834868` at start, `42.68 49.87 59.35 38/801 3108583` at end
- **Page cache**: warm (each fixture was generated or read just before its runs)

## Fixture and method

- `nc-datagen` with the `G1` seed `0x4E41_4E4F_4352_4B01`, `poison_every = 997`, CRC on; 10000000 positions, `slot_count = 1000000`, `barrier_every = 250000` (1280000128 bytes per fixture)
- Chain `fraud.spend,fraud.velocity,fraud.geo`, profile `account`, layout `fraud_auth`, default `--batch 4096 --ring 1024`, `--verify-ownership` omitted
- 3 timed runs per cell, each in fresh sink and savepoint files, each verified against the baseline digests before its time is kept
- Time: wall clock from spawning `run` to its exit; throughput: `records_in` of the stop line (every consumed record, control records included) / time

## Throughput (median of runs)

| Distribution | Runtime | Partition | Runs | Median wall (s) | Median throughput (M records/s) | Min–max (M records/s) |
|---|---|---|---|---|---|---|
| uniform | nc-rust-native | 3 | 3 | 24.828 | 0.40 | 0.26–0.43 |
| uniform | nc-rust-native | 2,1 | 3 | 56.936 | 0.18 | 0.13–0.45 |
| uniform | nc-rust-native | 1,1,1 | 3 | 99.799 | 0.10 | 0.09–0.11 |
| uniform | nc-rust-c-ffi | 3 | 3 | 53.658 | 0.19 | 0.16–0.23 |
| uniform | nc-rust-c-ffi | 2,1 | 3 | 57.467 | 0.17 | 0.15–0.20 |
| uniform | nc-rust-c-ffi | 1,1,1 | 3 | 72.046 | 0.14 | 0.14–0.17 |
| zipf | nc-rust-native | 3 | 3 | 59.269 | 0.17 | 0.17–0.19 |
| zipf | nc-rust-native | 2,1 | 3 | 79.581 | 0.13 | 0.13–0.15 |
| zipf | nc-rust-native | 1,1,1 | 3 | 60.255 | 0.17 | 0.14–0.18 |
| zipf | nc-rust-c-ffi | 3 | 3 | 40.471 | 0.25 | 0.24–0.25 |
| zipf | nc-rust-c-ffi | 2,1 | 3 | 45.251 | 0.22 | 0.21–0.24 |
| zipf | nc-rust-c-ffi | 1,1,1 | 3 | 40.616 | 0.25 | 0.25–0.28 |

## Baseline digests (`nc-rust --operator-impl native --partition 3`)

| Distribution | `egress.bin` SHA-256 | `dlq.bin` SHA-256 | `savepoint export` SHA-256 |
|---|---|---|---|
| uniform | `0dcc7705dc8025fa91b98d090471ba37521e864180e53ed9e796e080d030050e` | `8cca9f247159a5c138d2f0c62636d03a1ec19c2e60e724c019de94e1f087207f` | `2b48f16108fb0e7801fbe9a39719f180f2db933ba70a3f0aee73df0a0d2814aa` |
| zipf | `96afd1133cd2fb20a7333facfa0af3b53ddf4304f4a29213ed421884dc134658` | `d4259ecaa904ea63454904a06d845b53197b308e292b470c1d6c7bc2550af3f1` | `7a736ed046180dd4cbdde5cf9fbcf0ee682e6c52f54d781d2eca8c034f638e36` |

## Cells not run

| Distribution | Runtime | Partition | Reason |
|---|---|---|---|
| uniform | nc-go | 3 | toolchain missing: go |
| uniform | nc-go | 2,1 | toolchain missing: go |
| uniform | nc-go | 1,1,1 | toolchain missing: go |
| uniform | nc-elixir | 3 | toolchain missing: elixir |
| uniform | nc-elixir | 2,1 | toolchain missing: elixir |
| uniform | nc-elixir | 1,1,1 | toolchain missing: elixir |
| zipf | nc-go | 3 | toolchain missing: go |
| zipf | nc-go | 2,1 | toolchain missing: go |
| zipf | nc-go | 1,1,1 | toolchain missing: go |
| zipf | nc-elixir | 3 | toolchain missing: elixir |
| zipf | nc-elixir | 2,1 | toolchain missing: elixir |
| zipf | nc-elixir | 1,1,1 | toolchain missing: elixir |

## Verdict

`INCOMPLETE: 24 cells, 12 run, 12 passed, 0 failed, 12 unavailable; nc-elixir: 6 unavailable (toolchain missing: elixir); nc-go: 6 unavailable (toolchain missing: go); wall 2280.4 s`
