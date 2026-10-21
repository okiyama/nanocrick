---
parent: high-level-design
prefix: NC-GYM
---

# gym — Academic & Isolated Proving Grounds (`NC-GYM`)

Parent: `docs/high-level-design.md`
Depends on: `NC-LIB-ABI`, `NC-LIB-STATE`, `NC-LIB-RT`, `NC-LIB-CONF`
Specs: `gym-specs.md`
Targets: `gym/fraud-velocity/`, `gym/lob-matcher/`, `gym/chaos-backpressure/`, `gym/dual-stream-join/`

## 1. Context and Design Philosophy

`gym/` contains four isolated proving-ground workloads that exercise `libraries/` under controlled stress conditions with zero external UI, web server, or database dependencies. All canonical operator chains (`fraud.spend`, `fraud.velocity`, `fraud.geo`) and deterministic SplitMix64 fixture generators live in `libraries/conformance/` (`NC-LIB-CONF`), so `gym/` depends strictly downward on `libraries/`. Each workload maps to a within-leaf EARS spec facet under `NC-GYM`:

| Proving Ground | Path | Spec Facet | Milestone Scope | Layout & Profile |
|---|---|---|---|---|
| Fraud Velocity Benchmark | `gym/fraud-velocity/` | `NC-GYM-FRAUD` | **Active (M1–M4); M5 Perf Pass `[D]`** | `NC_LAYOUT_FRAUD_AUTH` (1); M1–M4: `NC_PROFILE_ACCOUNT` (1), M5 `[D]`: `NC_PROFILE_ACCOUNT_WINDOWED` (3) |
| LOB Matcher | `gym/lob-matcher/` | `NC-GYM-LOB` | Design-Only (`[D]`) | `NC_LAYOUT_LOB_ORDER` (2), `NC_PROFILE_ACCOUNT` / LOB slab |
| Chaos Backpressure | `gym/chaos-backpressure/` | `NC-GYM-CHAOS` | Design-Only (`[D]`) | `NC_LAYOUT_FRAUD_AUTH` (1), `NC_PROFILE_ACCOUNT` (1) |
| Dual-Stream Join | `gym/dual-stream-join/` | `NC-GYM-JOIN` | Design-Only (`[D]`) | `NC_LAYOUT_CLEARING_AUTH` (4) / `SETTLE` (5), `NC_PROFILE_ACCOUNT` (1) |

## 2. Fraud Velocity Benchmark Harness (`gym/fraud-velocity/`, facet `NC-GYM-FRAUD`) — [Active M1–M4; M5 `[D]`]

### 2.1 Benchmark harness over the `NC-LIB-CONF` reference operator chain (Active M1–M4)

`gym/fraud-velocity/` contains the benchmark harness and `RESULTS.md` template for the 3-operator reference fraud chain (`conformance-design.md` §3) and SplitMix64 fixture generator (`conformance-design.md` §4):
- **Benchmark scale**: `slot_count = 1,000,000` accounts (`64 MiB` live state, `64,036,864`-byte savepoint files), configurable record count (default `10,000,000` records, `barrier_every = 250,000`), evaluated under both `--dist uniform` and `--dist zipf` (Fisher–Yates-permuted `Zipf(s=1)`).
- **Alert rate by key distribution**: Under `--dist uniform` keys, the datagen thresholds produce a low single-digit alert (`EMIT`) rate; under `--dist zipf` keys with Profile 1 cumulative velocity (`fraud.velocity`), hot accounts exceed `tx_count > 25` early and flag permanently (`risk_flags[1] = 1`), so the alert rate exceeds 50%.
- **Cross-runtime & cross-topology evaluation (M1–M4)**: Executes `nc-rust` (`--operator-impl native` and `--operator-impl c-ffi`), `nc-go`, and `nc-elixir` on Profile 1 (`NC_PROFILE_ACCOUNT = 1`, `fraud.spend,fraud.velocity,fraud.geo`) across partitions `3` (1-stage), `2,1` (2-stage), and `1,1,1` (3-stage) with `--verify-ownership` omitted during timing runs, and verifies that all benchmark cells for a given generated fixture produce byte-identical `egress.bin`, `dlq.bin`, and `savepoint export` digests matching the baseline (`nc-rust --partition 3`) run.
- **`[D]` M5 benchmark fixtures on Profile 3 (`NC_PROFILE_ACCOUNT_WINDOWED = 3`)**: M5 benchmark fixtures use Profile 3 `NC_PROFILE_ACCOUNT_WINDOWED` with the windowed operator chain (`fraud.spend,fraud.velocity_windowed,fraud.geo`, `conformance-design.md` §3.3: 12 × 5-second `u16` buckets over a 60-second rolling window) so Zipf workloads measure realistic rolling velocity rather than permanent cumulative saturation, while `G1`–`G3` and their goldens stay on Profile 1.

### 2.2 M5 Hardware-Sympathetic Optimization Pass & `RESULTS.md` — [Design-Only `[D]`]

In M5 (`[D]`), `gym/fraud-velocity/` drives the hardware optimization pass on the reference machine (`Julian-desktop`: i5-12600K 6P+4E, AVX2 + SHA-NI, 32 GB RAM, Samsung 970 EVO Plus / 980 Gen3 NVMe), implemented in `nc-rust` behind individual CLI/feature flags:

1. **2 MiB Huge Pages (`--opt-thp`)**: `madvise(MADV_HUGEPAGE)` on the 64 MiB live state table, falling back cleanly to 4 KiB pages.
2. **Ingress-Lookahead Software Prefetch (`--opt-prefetch`)**: `StateTable::prefetch(domain_id)` $D$ records ahead in `apply_batch`.
3. **Key-Sharding Across P-Cores with E-Core I/O & Commits (`--opt-pcore-shard`)**: Pins stateful operator shards across the 6 P-cores while pinning source/sink I/O, SHA-NI 64 KiB Merkle leaf hashing, and A/B savepoint writes to the 4 E-cores. Each shard maintains its own **private 4 KiB dirty bitmap**, merged into `D` (`DA`/`DB`) at each `CHECKPOINT` barrier when stages quiesce, and terminal-stage output preserves exact ingress position order.
4. **`io_uring` with Registered Buffers & `SQPOLL` (`--opt-io-uring`)**.
5. **`O_DIRECT` Ingress (`--opt-odirect`)** over 4 KiB-aligned batch buffers.
6. **Non-Temporal AVX2 Streaming Copies (`--opt-nt-stores`)** for egress/DLQ sinks and A/B savepoint page writes.
7. **Stable Intra-Batch Radix Partitioning (`--opt-radix-batch`)**: Groups records within a batch (never crossing a `CHECKPOINT` barrier) by high bits of `domain_id` for L1d/L2 locality while preserving per-key relative order and restoring ingress order before terminal-stage output.

`gym/fraud-velocity/RESULTS.md` records:
- **Platform declaration**: `WSL2` vs. `native Linux` on the reference i5-12600K box.
- **Throughput matrix**: `runtime × optimization × {uniform, Zipf} × {cold NVMe, warm page cache}`.
- **Summary statistics**: Median and p99 across $\ge 5$ runs per cell.
- **Savepoint & SSD metrics**: Full commit latency, incremental commit latency, restore latency, and SSD bytes written per hour (checked against the 86.4 GiB/day budget on the 970 EVO Plus).
- **HLD & IaC feedback loop**: Compares measured figures against the HLD pre-measurement hypotheses, updates `docs/high-level-design.md`, and supplies the measured constants to `museum/infra/`.

## 3. Limit Order Book Matcher (`gym/lob-matcher/`, facet `NC-GYM-LOB`) — [Design-Only `[D]`]

Operates on `NC_LAYOUT_LOB_ORDER` (`layout_id = 2`, `nc_lob_order_payload_t` in `nanocrick_abi.h`):
- `domain_id` = symbol index, `category_code` = message type (`1 NEW`, `2 CANCEL`, `3 MODIFY`, `4 EXEC_REPORT`), `primary_value` = signed `price_ticks` (`i64`), `secondary_value` = `quantity` (`u64`), payload carries `order_id`, `orig_order_id`, `trader_id`, `side` (`1 BUY`, `2 SELL`), `time_in_force` (`1 DAY`, `2 IOC`, `3 FOK`), and `order_type` (`1 LIMIT`, `2 MARKET`).
- Matches orders in deterministic price-time (FIFO) priority within pre-allocated fixed-capacity order slabs using `[D]` Operator ABI v2 record emission (`NC-LIB-ABI-057`), benchmarked under both uniform and `Zipf(s=1)` symbol distributions.

## 4. Chaos Backpressure (`gym/chaos-backpressure/`, facet `NC-GYM-CHAOS`) — [Design-Only `[D]`]

Exercises the `NC-LIB-CONF` 3-operator fraud chain (`1,1,1` partition) under simultaneous:
- High-rate poison-pill and validation-fault floods (`dlq_reason` codes `1..11`);
- Periodic slow-sink stalls on the terminal stage's egress and DLQ sinks, filling bounded SPSC rings to `ring_capacity`.
- Verifies that peak RSS stays within Characteristic `C3` (`runtime-design.md` §8) and that final `egress`, `dlq`, and `savepoint export` digests match an unstalled run byte-for-byte.

## 5. Dual-Stream Sequence-Window Join (`gym/dual-stream-join/`, facet `NC-GYM-JOIN`) — [Design-Only `[D]`]

Operates on `NC_LAYOUT_CLEARING_AUTH` (`layout_id = 4`) and `NC_LAYOUT_CLEARING_SETTLE` (`layout_id = 5`, `nc_clearing_payload_t` in `nanocrick_abi.h`):
- `domain_id` = merchant index, `primary_value` = `amount_cents` (`i64`), `secondary_value` = `match_key` (`u64`), payload carries `auth_sequence_id`, `window_id`, and `currency_numeric`.
- Reconciles `AUTH` and `SETTLE` records within a deterministic sequence window and emits unmatched break alerts on window expiry.

## 6. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **Harness vs. reference operator location** | Reference fraud operators (`fraud.spend`, `fraud.velocity`, `fraud.geo`) and datagen live in `libraries/conformance/`; `gym/fraud-velocity/` holds only the benchmark harness and `RESULTS.md` | Defining the fraud operators inside `gym/fraud-velocity/` | Preserves the strict one-way dependency boundary (`gym/`, `zoo/`, `museum/` depend only on `libraries/`). |
| **Per-shard dirty tracking in M5 (`[D]`)** | Private 4 KiB dirty bitmaps per P-core shard, merged by bitwise OR at quiesced barriers | Atomic `fetch_or` on a single shared dirty bitmap | Avoids cross-core cache-line bouncing on hot bitmap words under uniform traffic and matches `state-design.md` §3. |
| **Windowed velocity profile in M5 (`[D]`)** | M5 benchmark fixtures use `[D]` Profile 3 `NC_PROFILE_ACCOUNT_WINDOWED` (`fraud.spend,fraud.velocity_windowed,fraud.geo`), while `G1`–`G3` and their goldens stay on Profile 1 (`fraud.velocity`) | Using Profile 1 cumulative velocity for M5 Zipf benchmarks, or changing Profile 1 operators | Under Zipf keys with cumulative velocity, hot accounts exceed `tx_count > 25` early and flag permanently (alert rate $> 50\%$); Profile 3's 60-second rolling window keeps M5 Zipf benchmarks realistic while preserving Profile 1's associative/commutative reference operators for M1–M4 conformance. |
