# gym — EARS Specs (`NC-GYM`)

Design: `gym-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

## Fraud Velocity (`NC-GYM-FRAUD`) — Active M1–M4

- [ ] **NC-GYM-FRAUD-001** — The `gym/fraud-velocity/` pipeline shall configure a 3-operator chain (`fraud.spend`, `fraud.velocity`, `fraud.geo`) for `NC_LAYOUT_FRAUD_AUTH` (`1`) and `NC_PROFILE_ACCOUNT` (`1`) with pairwise-disjoint `owned_slot_bytes` masks (`0x0000_0001_0000_00FF`, `0x0000_0002_0000_FF00`, `0x0000_0004_FFFF_0000`) and `owned_scratch_bytes` masks (`0x0001`, `0x0002`, `0x0000`).
- [ ] **NC-GYM-FRAUD-002** — When `fraud.spend` (operator 0) receives a record with `timestamp_ns == 0`, it shall return `NC_VERDICT_REJECT` (`3`) so the host restores the slot and routes the record to the DLQ with reason `NC_DLQ_OPERATOR_REJECT` (`11`).
- [ ] **NC-GYM-FRAUD-003** — When `fraud.spend` (operator 0) receives a record with `timestamp_ns != 0`, it shall update `total_spend_cents = wrapping_add_i64(total_spend_cents, primary_value)`, set `risk_flags[0] = 1` if `primary_value > 500_000`, copy `risk_flags[0]` into `op_scratch[0]`, and return `NC_VERDICT_PASS` (`0`).
- [ ] **NC-GYM-FRAUD-004** — When `fraud.velocity` (operator 1) receives a record, it shall update `tx_count = wrapping_add_u64(tx_count, 1)`, set `risk_flags[1] = 1` if `tx_count > 25`, copy `risk_flags[1]` into `op_scratch[1]`, and return `NC_VERDICT_PASS` (`0`).
- [ ] **NC-GYM-FRAUD-005** — When `fraud.geo` (operator 2) receives a non-late record (`last_timestamp_ns == 0` or `timestamp_ns >= last_timestamp_ns`), it shall set `risk_flags[2] = 1` if `last_timestamp_ns != 0` and `secondary_value != last_geo_hash` and `(timestamp_ns - last_timestamp_ns) < 60_000_000_000`, and shall then set `last_timestamp_ns = timestamp_ns` and `last_geo_hash = secondary_value`.
- [ ] **NC-GYM-FRAUD-006** — When `fraud.geo` (operator 2) receives a late record (`last_timestamp_ns != 0` and `timestamp_ns < last_timestamp_ns`), it shall not evaluate the geo-jump rule and shall leave both `last_timestamp_ns` and `last_geo_hash` unchanged.
- [ ] **NC-GYM-FRAUD-007** — After updating state on a record, `fraud.geo` (operator 2) shall return `NC_VERDICT_EMIT` (`1`) if `(op_scratch[0] | op_scratch[1] | risk_flags[2]) != 0`, and `NC_VERDICT_PASS` (`0`) otherwise.
- [ ] **NC-GYM-FRAUD-008** — Running `gym/fraud-velocity/` across partitions `3` (1-stage), `2,1` (2-stage), and `1,1,1` (3-stage) in `nc-rust`, `nc-go`, and `nc-elixir` on both uniform and Zipf fixtures shall produce byte-identical `egress`, `dlq`, and `savepoint export` files.

## Fraud Velocity M5 Performance Pass (`NC-GYM-FRAUD`)

- [D] **NC-GYM-FRAUD-010** — In M5, `gym/fraud-velocity/` shall benchmark each optimization flag (`--opt-thp`, `--opt-prefetch`, `--opt-pcore-shard`, `--opt-io-uring`, `--opt-odirect`, `--opt-nt-stores`, `--opt-radix-batch`) across `{uniform, Zipf} × {cold NVMe, warm page cache}` over at least 5 runs per cell and write median/p99 throughput, full/incremental commit latency, restore latency, SSD bytes/hour, and execution platform (`WSL2` vs. `native Linux`) to `gym/fraud-velocity/RESULTS.md`.

## Other Proving Grounds (`[D]` Deferred)

- [D] **NC-GYM-LOB-001** — Where `gym/lob-matcher/` is enabled (`NC_LAYOUT_LOB_ORDER`), the matcher shall execute price-time (FIFO) priority matching in fixed-point integer ticks with zero steady-state heap allocations under both uniform and Zipf symbol distributions.
- [D] **NC-GYM-CHAOS-001** — Where `gym/chaos-backpressure/` is enabled, injecting a poison-pill flood alongside periodic terminal-stage sink stalls shall maintain peak RSS within `Characteristic C3` and produce byte-identical final `egress`, `dlq`, and `savepoint export` outputs to an unstalled run.
- [D] **NC-GYM-JOIN-001** — Where `gym/dual-stream-join/` is enabled (`NC_LAYOUT_CLEARING_AUTH` / `NC_LAYOUT_CLEARING_SETTLE`), the reconciler shall deterministically match `AUTH` and `SETTLE` records within the configured sequence window and emit break alerts on window expiry.
