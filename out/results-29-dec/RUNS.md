# Runs for the card-year rows at 2381b558, laptop

HEAD of the rows: 2381b558f7d5ed58aec36a747ae5ce686ea90f86
Build: cargo build --release -p nc-gym-card into target/results-29-dec/build, rustc 1.101.0, clean tree. Each run under flock /home/julian/Projects/machine.lock, one per hold; logs in target/results-29-dec/.

- **kills-fast** `/home/julian/Projects/nanocrick-results/target/results-29-dec/build/release/card-year attack kills --scale fast --record`
  - start 2026-12-29T07:45:04-05:00, end 2026-12-29T07:45:05-05:00, 1 s, exit 0; mains 1 at start, 1 at end, battery 100 %, load before 2.70 4.47 7.35
  - suite kills, scale fast: passed
  -     cases: 12 passed, 0 failed
- **barriers-fast** `/home/julian/Projects/nanocrick-results/target/results-29-dec/build/release/card-year attack barriers --scale fast --record`
  - start 2026-12-29T07:50:42-05:00, end 2026-12-29T07:50:44-05:00, 2 s, exit 0; mains 1 at start, 1 at end, battery 100 %, load before 7.92 6.66 7.45
  - suite barriers, scale fast: passed
  -     cases: 395 passed, 0 failed
- **sim-fast** `/home/julian/Projects/nanocrick-results/target/results-29-dec/build/release/card-year attack sim --scale fast --record`
  - start 2026-12-29T07:59:46-05:00, end 2026-12-29T07:59:46-05:00, 0 s, exit 0; mains 1 at start, 1 at end, battery 100 %, load before 2.97 5.57 6.84
  - suite sim, scale fast: passed
  -     cases: 323 passed, 0 failed
