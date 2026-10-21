# gym — EARS Specs (`NC-GYM`)

Design: `gym-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

## Fraud Velocity Benchmark Harness (`NC-GYM-FRAUD`) — Active M1–M4

- [ ] **NC-GYM-FRAUD-001** — The `gym/fraud-velocity/` benchmark harness shall invoke the `NC-LIB-CONF` reference fraud operator chain (`fraud.spend,fraud.velocity,fraud.geo`) and SplitMix64 fixture generator across `nc-rust` (`--operator-impl native` and `--operator-impl c-ffi`), `nc-go`, and `nc-elixir` for partitions `3`, `2,1`, and `1,1,1` under both `--dist uniform` and `--dist zipf` distributions.
- [ ] **NC-GYM-FRAUD-002** — After executing any benchmark matrix cell in `gym/fraud-velocity/` (with `--verify-ownership` omitted during timing runs), the harness shall verify that `egress.bin`, `dlq.bin`, and `savepoint export` match the baseline (`nc-rust --partition 3`) SHA-256 digests for that generated fixture before recording timing results.

## Fraud Velocity M5 Performance Pass (`NC-GYM-FRAUD`, `[D]` Deferred)

- [D] **NC-GYM-FRAUD-010** — Where the M5 performance pass is enabled, `gym/fraud-velocity/` shall run M5 benchmark fixtures on Profile 3 (`NC_PROFILE_ACCOUNT_WINDOWED = 3`) with the windowed fraud chain (`fraud.spend,fraud.velocity_windowed,fraud.geo`), benchmark each optimization flag (`--opt-thp`, `--opt-prefetch`, `--opt-pcore-shard`, `--opt-io-uring`, `--opt-odirect`, `--opt-nt-stores`, `--opt-radix-batch`) across `{uniform, Zipf} × {cold NVMe, warm page cache}` over at least 5 runs per cell, and write median/p99 throughput, full/incremental commit latency, restore latency, SSD bytes/hour, and execution platform (`WSL2` vs. `native Linux`) to `gym/fraud-velocity/RESULTS.md`.

## Other Proving Grounds (`[D]` Deferred)

- [D] **NC-GYM-LOB-001** — Where `gym/lob-matcher/` is enabled (`NC_LAYOUT_LOB_ORDER`), the matcher shall execute price-time (FIFO) priority matching in fixed-point integer ticks with zero steady-state heap allocations under both uniform and Zipf symbol distributions.
- [D] **NC-GYM-CHAOS-001** — Where `gym/chaos-backpressure/` is enabled, injecting a poison-pill flood alongside periodic terminal-stage sink stalls shall maintain peak RSS within `Characteristic C3` and produce byte-identical final `egress`, `dlq`, and `savepoint export` outputs to an unstalled run.
- [D] **NC-GYM-JOIN-001** — Where `gym/dual-stream-join/` is enabled (`NC_LAYOUT_CLEARING_AUTH` / `NC_LAYOUT_CLEARING_SETTLE`), the reconciler shall deterministically match `AUTH` and `SETTLE` records within the configured sequence window and emit break alerts on window expiry.
